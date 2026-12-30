package com.waveforge.studio

import android.annotation.SuppressLint
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.AudioTrack
import android.media.MediaRecorder
import android.os.Environment
import java.io.File
import java.io.RandomAccessFile
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.log10
import kotlin.math.pow
import kotlin.math.sin
import kotlin.math.tanh

/**
 * Real-time 48 kHz Kotlin DSP engine for Android (phone mic or Elgato Wave Neo over USB-C).
 * Chain: Input Gain -> 80 Hz HPF -> Noise Gate -> Compressor -> Demonic Pitch -> Reverb -> ClipGuard Limiter.
 */
class AudioDspEngine(private val onPeakDb: (Float) -> Unit) {
    private val sampleRate = 48_000
    private val bufFrames = 480
    @Volatile private var running = false
    @Volatile private var recording = false
    private var worker: Thread? = null

    @Volatile var inputGainDb: Float = 3.0f
    @Volatile var gateThreshDb: Float = -42.0f
    @Volatile var hpfEnabled: Boolean = true
    @Volatile var compEnabled: Boolean = true
    @Volatile var demonicEnabled: Boolean = false
    @Volatile var reverbEnabled: Boolean = false
    @Volatile var lastSavedPath: String? = null

    @Volatile private var wavFile: RandomAccessFile? = null
    @Volatile private var wavDataBytes: Long = 0

    // HPF state (1st-order RC high-pass @ 80 Hz)
    private var hpfPrevIn = 0f
    private var hpfPrevOut = 0f

    // Gate & compressor envelopes
    private var gateEnv = 0f
    private var gateGain = 1f
    private var compEnv = -90f

    // Dual-tap pitch shifter (DemonicFX)
    private val pitchBuf = FloatArray(4096)
    private var pitchW = 0
    private var pitchPhase = 0f

    // Lightweight comb reverb delay
    private val revBuf = FloatArray(4800)
    private var revIdx = 0

    fun isRunning(): Boolean = running
    fun isRecording(): Boolean = recording

    @SuppressLint("MissingPermission")
    fun start() {
        if (running) return
        val minIn = AudioRecord.getMinBufferSize(
            sampleRate, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT
        ).coerceAtLeast(bufFrames * 4)
        val minOut = AudioTrack.getMinBufferSize(
            sampleRate, AudioFormat.CHANNEL_OUT_MONO, AudioFormat.ENCODING_PCM_16BIT
        ).coerceAtLeast(bufFrames * 4)

        val recorder = AudioRecord(
            MediaRecorder.AudioSource.MIC,
            sampleRate,
            AudioFormat.CHANNEL_IN_MONO,
            AudioFormat.ENCODING_PCM_16BIT,
            minIn
        )
        val track = AudioTrack.Builder()
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                    .build()
            )
            .setAudioFormat(
                AudioFormat.Builder()
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                    .setSampleRate(sampleRate)
                    .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                    .build()
            )
            .setBufferSizeInBytes(minOut)
            .setTransferMode(AudioTrack.MODE_STREAM)
            .build()

        running = true
        recorder.startRecording()
        track.play()

        worker = Thread {
            val shortIn = ShortArray(bufFrames)
            val shortOut = ShortArray(bufFrames)
            val pcmBytes = ByteArray(bufFrames * 2)
            val alpha = 1f / (1f + (2f * PI.toFloat() * 80f / sampleRate))
            var meterTick = 0

            while (running) {
                val n = recorder.read(shortIn, 0, bufFrames)
                if (n <= 0) continue

                val inGain = 10f.pow(inputGainDb / 20f)
                val gateLin = 10f.pow(gateThreshDb / 20f)
                var peak = 0f

                for (i in 0 until n) {
                    var s = (shortIn[i] / 32768f) * inGain

                    // 80 Hz HPF
                    if (hpfEnabled) {
                        val y = alpha * (hpfPrevOut + s - hpfPrevIn)
                        hpfPrevIn = s
                        hpfPrevOut = y
                        s = y
                    }

                    // Noise Gate
                    val a = abs(s)
                    gateEnv = if (a > gateEnv) gateEnv * 0.9f + a * 0.1f else gateEnv * 0.9992f + a * 0.0008f
                    val tgtGate = if (gateEnv >= gateLin) 1f else 0.03f
                    gateGain = gateGain * 0.992f + tgtGate * 0.008f
                    s *= gateGain

                    // Broadcast Compressor
                    if (compEnabled) {
                        val db = if (abs(s) > 1e-5f) 20f * log10(abs(s)) else -90f
                        compEnv = if (db > compEnv) compEnv * 0.95f + db * 0.05f else compEnv * 0.998f + db * 0.002f
                        if (compEnv > -20f) {
                            val over = compEnv + 20f
                            val gr = -over * 0.7f
                            s *= 10f.pow((gr + 3.5f) / 20f)
                        } else {
                            s *= 10f.pow(3.5f / 20f)
                        }
                    }

                    // DemonicFX Pitch Shift (-4.5 semitones + grit)
                    if (demonicEnabled) {
                        pitchBuf[pitchW] = s
                        val p0 = pitchPhase
                        val p1 = (p0 + 0.5f) % 1f
                        val d0 = 4f + p0 * 1200f
                        val d1 = 4f + p1 * 1200f
                        val r0 = ((pitchW - d0.toInt()) + 4096) and 4095
                        val r1 = ((pitchW - d1.toInt()) + 4096) and 4095
                        val w0 = 0.5f * (1f - cos(2f * PI.toFloat() * p0))
                        val w1 = 0.5f * (1f - cos(2f * PI.toFloat() * p1))
                        val shifted = pitchBuf[r0] * w0 + pitchBuf[r1] * w1
                        pitchPhase = (pitchPhase + 0.00019f) % 1f
                        pitchW = (pitchW + 1) and 4095
                        s = tanh(shifted * 1.9f) * 0.85f
                    }

                    // ReverbFX Space (lightweight feedback comb)
                    if (reverbEnabled) {
                        val delayed = revBuf[revIdx]
                        revBuf[revIdx] = s + delayed * 0.58f
                        revIdx = (revIdx + 1) % revBuf.size
                        s = s * 0.85f + delayed * 0.35f
                    }

                    // ClipGuard Soft Limiter (-1.0 dBFS ceiling)
                    s = (s.coerceIn(-1.5f, 1.5f)).let { if (abs(it) > 0.89f) tanh(it) * 0.89f else it }
                    val ap = abs(s)
                    if (ap > peak) peak = ap

                    val v = (s * 32767f).toInt().coerceIn(-32768, 32767).toShort()
                    shortOut[i] = v
                    pcmBytes[i * 2] = (v.toInt() and 0xFF).toByte()
                    pcmBytes[i * 2 + 1] = ((v.toInt() shr 8) and 0xFF).toByte()
                }

                track.write(shortOut, 0, n)

                wavFile?.let { raf ->
                    try {
                        raf.write(pcmBytes, 0, n * 2)
                        wavDataBytes += (n * 2).toLong()
                    } catch (_: Exception) { }
                }

                meterTick++
                if (meterTick >= 3) {
                    meterTick = 0
                    val db = if (peak > 1e-5f) 20f * log10(peak) else -90f
                    onPeakDb(db)
                }
            }

            stopRecording()
            try { recorder.stop(); recorder.release() } catch (_: Exception) {}
            try { track.stop(); track.release() } catch (_: Exception) {}
        }.apply { start() }
    }

    fun startRecording(): String {
        val dir = File(
            Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_MUSIC),
            "WaveForge"
        )
        dir.mkdirs()
        val f = File(dir, "WaveForge_${System.currentTimeMillis() / 1000}.wav")
        val raf = RandomAccessFile(f, "rw")
        raf.write(wavHeader(0))
        wavDataBytes = 0
        wavFile = raf
        recording = true
        lastSavedPath = f.absolutePath
        return f.absolutePath
    }

    fun stopRecording() {
        recording = false
        val raf = wavFile ?: return
        wavFile = null
        try {
            raf.seek(0)
            raf.write(wavHeader(wavDataBytes.toInt()))
            raf.close()
        } catch (_: Exception) {}
    }

    fun stop() {
        running = false
        worker?.join(600)
        worker = null
    }

    private fun wavHeader(dataBytes: Int): ByteArray {
        val buf = ByteBuffer.allocate(44).order(ByteOrder.LITTLE_ENDIAN)
        buf.put("RIFF".toByteArray())
        buf.putInt(36 + dataBytes)
        buf.put("WAVE".toByteArray())
        buf.put("fmt ".toByteArray())
        buf.putInt(16)
        buf.putShort(1)
        buf.putShort(1)
        buf.putInt(sampleRate)
        buf.putInt(sampleRate * 2)
        buf.putShort(2)
        buf.putShort(16)
        buf.put("data".toByteArray())
        buf.putInt(dataBytes)
        return buf.array()
    }
}
