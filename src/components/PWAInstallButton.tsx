import React, { useState } from 'react';
import { Download, Smartphone, X } from 'lucide-react';
import { usePWAInstall } from '../hooks/usePWAInstall';

interface PWAInstallButtonProps {
  compact?: boolean;
}

export const PWAInstallButton: React.FC<PWAInstallButtonProps> = ({ compact = false }) => {
  const { isInstallable, isInstalled, isIOS, install } = usePWAInstall();
  const [showGuide, setShowGuide] = useState(false);

  if (isInstalled) {
    return null;
  }

  if (isInstallable) {
    return (
      <button
        type="button"
        onClick={install}
        className={`inline-flex items-center justify-center gap-1.5 rounded-xl bg-emerald-600 hover:bg-emerald-700 text-white font-bold transition-colors whitespace-nowrap shrink-0 ${
          compact ? 'px-3 min-h-[36px] text-xs' : 'w-full min-h-[44px] px-4 text-xs'
        }`}
      >
        <Download className="w-3.5 h-3.5" />
        <span>Cài đặt ứng dụng</span>
      </button>
    );
  }

  if (isIOS || !compact) {
    return (
      <>
        <button
          type="button"
          onClick={() => setShowGuide(true)}
          className={`inline-flex items-center justify-center gap-1.5 rounded-xl border border-slate-200 bg-slate-50 hover:bg-slate-100 text-slate-800 font-bold transition-colors whitespace-nowrap shrink-0 ${
            compact ? 'px-3 min-h-[36px] text-xs' : 'w-full min-h-[44px] px-4 text-xs'
          }`}
        >
          <Smartphone className="w-3.5 h-3.5" />
          <span>{isIOS ? 'Cài lên iPhone / iPad' : 'Hướng dẫn cài lên màn hình'}</span>
        </button>

        {showGuide && (
          <div
            className="fixed inset-0 z-50 bg-slate-900/50 backdrop-blur-xs flex items-center justify-center p-4"
            onClick={() => setShowGuide(false)}
          >
            <div
              className="bg-white w-full max-w-xs rounded-2xl p-5 space-y-3 shadow-2xl border border-slate-200"
              onClick={(e) => e.stopPropagation()}
            >
              <div className="flex items-center justify-between">
                <h3 className="text-sm font-bold text-slate-900">
                  {isIOS ? 'Cài trên iPhone / iPad' : 'Cài ứng dụng lên điện thoại'}
                </h3>
                <button
                  type="button"
                  onClick={() => setShowGuide(false)}
                  aria-label="Đóng"
                  className="min-w-[36px] min-h-[36px] flex items-center justify-center rounded-lg text-slate-400 hover:bg-slate-100 hover:text-slate-700"
                >
                  <X className="w-4 h-4" />
                </button>
              </div>
              {isIOS ? (
                <p className="text-xs text-slate-600 leading-relaxed">
                  1. Mở trang bằng <strong>Safari</strong> và bấm nút <strong>Chia sẻ (Share)</strong> ở thanh dưới.<br />
                  2. Cuộn xuống và chọn <strong>Thêm vào MH chính (Add to Home Screen)</strong>.
                </p>
              ) : (
                <p className="text-xs text-slate-600 leading-relaxed">
                  1. Mở trang bằng <strong>Chrome</strong> và bấm nút <strong>Menu (⋮)</strong> ở góc trên.<br />
                  2. Chọn <strong>Cài đặt ứng dụng / Thêm vào màn hình chính</strong> để dùng toàn màn hình ngoại tuyến.
                </p>
              )}
              <button
                type="button"
                onClick={() => setShowGuide(false)}
                className="w-full min-h-[44px] rounded-xl bg-slate-900 hover:bg-slate-800 text-white text-xs font-bold"
              >
                Đã hiểu
              </button>
            </div>
          </div>
        )}
      </>
    );
  }

  return null;
};
