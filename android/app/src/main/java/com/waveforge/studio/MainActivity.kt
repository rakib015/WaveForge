package com.waveforge.studio

import android.Manifest
import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.os.Bundle
import android.view.View
import android.view.WindowManager
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import com.google.android.material.button.MaterialButton
import com.google.android.material.materialswitch.MaterialSwitch

class MainActivity : AppCompatActivity() {
    private lateinit var dsp: AudioDspEngine
    private lateinit var webDeck: WebView
    private lateinit var etServerUrl: EditText
    private lateinit var tvMeterStatus: TextView
    private lateinit var pbVuMeter: ProgressBar
    private lateinit var btnToggleEngine: MaterialButton
    private lateinit var btnToggleRecord: MaterialButton
    private lateinit var tvRecPath: TextView

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        setContentView(R.layout.activity_main)

        val prefs = getSharedPreferences("waveforge", Context.MODE_PRIVATE)
        val panelDeck = findViewById<LinearLayout>(R.id.panelDeck)
        val panelStudio = findViewById<ScrollView>(R.id.panelStudio)
        val btnModeDeck = findViewById<MaterialButton>(R.id.btnModeDeck)
        val btnModeStudio = findViewById<MaterialButton>(R.id.btnModeStudio)

        etServerUrl = findViewById(R.id.etServerUrl)
        webDeck = findViewById(R.id.webDeck)
        tvMeterStatus = findViewById(R.id.tvMeterStatus)
        pbVuMeter = findViewById(R.id.pbVuMeter)
        btnToggleEngine = findViewById(R.id.btnToggleEngine)
        btnToggleRecord = findViewById(R.id.btnToggleRecord)
        tvRecPath = findViewById(R.id.tvRecPath)

        // Setup WebView for Wireless Stream Deck remote
        webDeck.webViewClient = WebViewClient()
        webDeck.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            mixedContentMode = WebSettings.MIXED_CONTENT_ALWAYS_ALLOW
            cacheMode = WebSettings.LOAD_DEFAULT
        }
        val savedUrl = prefs.getString("deck_url", "") ?: ""
        if (savedUrl.isNotEmpty()) {
            etServerUrl.setText(savedUrl)
            webDeck.loadUrl(savedUrl)
        }

        findViewById<MaterialButton>(R.id.btnConnectDeck).setOnClickListener {
            var url = etServerUrl.text.toString().trim()
            if (url.isNotEmpty()) {
                if (!url.startsWith("http://") && !url.startsWith("https://")) {
                    url = "http://$url"
                }
                if (!url.contains("#deck")) {
                    url = url.trimEnd('/') + "/#deck"
                }
                prefs.edit().putString("deck_url", url).apply()
                etServerUrl.setText(url)
                webDeck.loadUrl(url)
            }
        }

        // Mode Switching
        btnModeDeck.setOnClickListener {
            panelDeck.visibility = View.VISIBLE
            panelStudio.visibility = View.GONE
        }
        btnModeStudio.setOnClickListener {
            panelDeck.visibility = View.GONE
            panelStudio.visibility = View.VISIBLE
        }

        // Portable DSP Engine
        dsp = AudioDspEngine { db ->
            runOnUiThread {
                val pct = (((db + 60f) / 60f) * 100f).toInt().coerceIn(0, 100)
                pbVuMeter.progress = pct
                val recTag = if (dsp.isRecording()) "  •  REC" else ""
                val dbText = if (db <= -89f) "-∞" else String.format("%.1f", db)
                tvMeterStatus.text = "Peak: $dbText dBFS  •  Live 48kHz$recTag"
            }
        }

        btnToggleEngine.setOnClickListener {
            if (!dsp.isRunning()) {
                if (!ensureMicPermission()) return@setOnClickListener
                dsp.start()
                btnToggleEngine.text = "Stop Mic Monitor"
            } else {
                dsp.stop()
                btnToggleEngine.text = "Start Mic Monitor"
                btnToggleRecord.text = "Record WAV"
                tvMeterStatus.text = "Peak: -∞ dBFS  •  Engine Stopped"
                pbVuMeter.progress = 0
            }
        }

        btnToggleRecord.setOnClickListener {
            if (!dsp.isRecording()) {
                if (!ensureMicPermission()) return@setOnClickListener
                if (!dsp.isRunning()) {
                    dsp.start()
                    btnToggleEngine.text = "Stop Mic Monitor"
                }
                val path = dsp.startRecording()
                btnToggleRecord.text = "Stop & Save WAV"
                tvRecPath.text = "Recording to:\n$path"
            } else {
                dsp.stopRecording()
                btnToggleRecord.text = "Record WAV"
                Toast.makeText(this, "Saved: ${dsp.lastSavedPath}", Toast.LENGTH_LONG).show()
                tvRecPath.text = "Last saved:\n${dsp.lastSavedPath}"
            }
        }

        val tvGain = findViewById<TextView>(R.id.tvGainLabel)
        findViewById<SeekBar>(R.id.sbGain).setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
            override fun onProgressChanged(sb: SeekBar?, p: Int, fromUser: Boolean) {
                val db = (p - 12).toFloat()
                dsp.inputGainDb = db
                tvGain.text = String.format("Input Gain: %+.1f dB", db)
            }
            override fun onStartTrackingTouch(sb: SeekBar?) {}
            override fun onStopTrackingTouch(sb: SeekBar?) {}
        })

        val tvGate = findViewById<TextView>(R.id.tvGateLabel)
        findViewById<SeekBar>(R.id.sbGate).setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
            override fun onProgressChanged(sb: SeekBar?, p: Int, fromUser: Boolean) {
                val db = (-70 + p).toFloat()
                dsp.gateThreshDb = db
                tvGate.text = String.format("Noise Gate: %.0f dB", db)
            }
            override fun onStartTrackingTouch(sb: SeekBar?) {}
            override fun onStopTrackingTouch(sb: SeekBar?) {}
        })

        findViewById<MaterialSwitch>(R.id.swHpf).setOnCheckedChangeListener { _, checked -> dsp.hpfEnabled = checked }
        findViewById<MaterialSwitch>(R.id.swComp).setOnCheckedChangeListener { _, checked -> dsp.compEnabled = checked }
        findViewById<MaterialSwitch>(R.id.swDemonic).setOnCheckedChangeListener { _, checked -> dsp.demonicEnabled = checked }
        findViewById<MaterialSwitch>(R.id.swReverb).setOnCheckedChangeListener { _, checked -> dsp.reverbEnabled = checked }
    }

    private fun ensureMicPermission(): Boolean {
        val granted = ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED
        if (!granted) {
            ActivityCompat.requestPermissions(this, arrayOf(Manifest.permission.RECORD_AUDIO), 101)
            return false
        }
        return true
    }

    override fun onDestroy() {
        dsp.stop()
        super.onDestroy()
    }
}
