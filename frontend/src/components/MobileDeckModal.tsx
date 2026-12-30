import { useEffect, useState } from 'react';
import QRCode from 'qrcode';
import { Check, Copy, ExternalLink, Smartphone, X } from 'lucide-react';
import { fetchNetworkInfo } from '../api';
import type { NetworkInfo } from '../types';

interface MobileDeckModalProps {
  open: boolean;
  onClose: () => void;
}

export function MobileDeckModal({ open, onClose }: MobileDeckModalProps) {
  const [net, setNet] = useState<NetworkInfo | null>(null);
  const [qrUrl, setQrUrl] = useState<string>('');
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!open) return;
    fetchNetworkInfo()
      .then(async (info) => {
        setNet(info);
        const dataUrl = await QRCode.toDataURL(info.deck_url, {
          width: 240,
          margin: 2,
          color: { dark: '#07090d', light: '#f1f5f9' },
        });
        setQrUrl(dataUrl);
      })
      .catch(() => {});
  }, [open]);

  if (!open) return null;

  const copyUrl = () => {
    if (!net) return;
    void navigator.clipboard.writeText(net.deck_url);
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 backdrop-blur-sm p-4">
      <div className="w-full max-w-md rounded-2xl border border-obsidian-700 bg-obsidian-900 shadow-2xl overflow-hidden">
        <div className="flex items-center justify-between border-b border-obsidian-800 px-5 py-3.5">
          <div className="flex items-center gap-2">
            <Smartphone className="h-4.5 w-4.5 text-emerald-300" />
            <h2 className="text-sm font-bold text-slate-100">
              Wireless Stream Deck (Phone &amp; Tablet)
            </h2>
          </div>
          <button
            onClick={onClose}
            className="rounded-md p-1 text-slate-400 hover:bg-obsidian-800 hover:text-slate-100"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="p-6 space-y-4 text-center">
          <p className="text-xs text-slate-400">
            Scan with your phone or tablet on the same Wi-Fi to turn it into a{' '}
            <strong className="text-emerald-300">free wireless Elgato Stream Deck</strong> — control
            Mute, Voice FX, Music Ducking, Studio Recording &amp; all 12 Soundboard pads!
          </p>

          {qrUrl ? (
            <div className="mx-auto w-fit rounded-2xl bg-slate-100 p-2 shadow-xl">
              <img src={qrUrl} alt="Wireless Stream Deck QR Code" className="h-48 w-48 block rounded-lg" />
            </div>
          ) : (
            <div className="mx-auto flex h-48 w-48 items-center justify-center rounded-2xl bg-obsidian-950 text-xs text-slate-500 ring-1 ring-obsidian-800">
              Generating QR...
            </div>
          )}

          {net && (
            <div className="flex items-center gap-2 rounded-xl bg-obsidian-950 px-3 py-2 ring-1 ring-obsidian-800">
              <span className="font-mono text-xs text-cyan-300 truncate flex-1 text-left">
                {net.deck_url}
              </span>
              <button
                onClick={copyUrl}
                className="flex items-center gap-1 rounded-md bg-obsidian-800 px-2.5 py-1 text-[11px] font-semibold text-slate-200 hover:text-cyan-300 transition shrink-0"
              >
                {copied ? <Check className="h-3 w-3 text-emerald-400" /> : <Copy className="h-3 w-3" />}
                {copied ? 'Copied' : 'Copy'}
              </button>
            </div>
          )}

          <div className="flex items-center justify-center gap-2 pt-1">
            <a
              href="/#deck"
              target="_blank"
              rel="noreferrer"
              className="flex items-center gap-1.5 rounded-lg bg-obsidian-800 px-3.5 py-2 text-xs font-semibold text-slate-200 ring-1 ring-obsidian-600 hover:text-cyan-300 transition"
            >
              Preview Deck <ExternalLink className="h-3.5 w-3.5" />
            </a>
            <button
              onClick={onClose}
              className="rounded-lg bg-emerald-500 px-5 py-2 text-xs font-bold text-obsidian-950 hover:bg-emerald-400 transition"
            >
              Done
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
