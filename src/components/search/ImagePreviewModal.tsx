import { useState, useEffect } from 'react';
import { X, ExternalLink, Download, Loader2, Check, AlertCircle } from 'lucide-react';
import type { SearchResult } from '../../types';

interface ImagePreviewModalProps {
  result: SearchResult;
  onClose: () => void;
  onDownload: () => Promise<void>;
  isDownloaded: boolean;
}

type QualityLevel = 'low' | 'medium' | 'high' | 'ultra';

function getQualityLevel(width: number, height: number): QualityLevel {
  const megapixels = (width * height) / 1_000_000;
  if (megapixels >= 8) return 'ultra';     // 4K+
  if (megapixels >= 2) return 'high';       // Full HD+
  if (megapixels >= 0.9) return 'medium';   // HD
  return 'low';
}

function getQualityColor(level: QualityLevel): string {
  switch (level) {
    case 'ultra': return 'text-purple-400 bg-purple-900/30';
    case 'high': return 'text-green-400 bg-green-900/30';
    case 'medium': return 'text-yellow-400 bg-yellow-900/30';
    case 'low': return 'text-red-400 bg-red-900/30';
  }
}

function getQualityLabel(level: QualityLevel): string {
  switch (level) {
    case 'ultra': return '4K+ Ultra HD';
    case 'high': return 'High Quality';
    case 'medium': return 'Medium Quality';
    case 'low': return 'Low Quality';
  }
}

export function ImagePreviewModal({
  result,
  onClose,
  onDownload,
  isDownloaded,
}: ImagePreviewModalProps) {
  const [isLoading, setIsLoading] = useState(true);
  const [isDownloading, setIsDownloading] = useState(false);
  const [imageError, setImageError] = useState(false);

  const qualityLevel = getQualityLevel(result.width, result.height);
  const megapixels = ((result.width * result.height) / 1_000_000).toFixed(1);

  useEffect(() => {
    const handleEscape = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        onClose();
      }
    };
    document.addEventListener('keydown', handleEscape);
    return () => document.removeEventListener('keydown', handleEscape);
  }, [onClose]);

  const handleDownload = async () => {
    setIsDownloading(true);
    try {
      await onDownload();
    } finally {
      setIsDownloading(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/80">
      {/* Backdrop */}
      <div className="absolute inset-0" onClick={onClose} />

      {/* Modal */}
      <div className="relative bg-gray-900 rounded-lg shadow-2xl max-w-6xl w-full max-h-[90vh] overflow-hidden flex flex-col">
        {/* Header */}
        <div className="flex items-center justify-between p-4 border-b border-gray-700">
          <div className="flex items-center gap-4">
            <span className="px-3 py-1 bg-gray-800 text-white text-sm rounded capitalize">
              {result.source}
            </span>
            <span className={`px-3 py-1 rounded text-sm ${getQualityColor(qualityLevel)}`}>
              {getQualityLabel(qualityLevel)}
            </span>
          </div>
          <button
            onClick={onClose}
            className="p-2 hover:bg-gray-800 rounded-lg transition-colors"
          >
            <X className="w-5 h-5 text-gray-400" />
          </button>
        </div>

        {/* Image container */}
        <div className="flex-1 overflow-auto p-4 flex items-center justify-center bg-gray-950">
          {isLoading && !imageError && (
            <div className="absolute inset-0 flex items-center justify-center">
              <Loader2 className="w-8 h-8 text-gray-400 animate-spin" />
            </div>
          )}

          {imageError ? (
            <div className="flex flex-col items-center gap-4 text-gray-400">
              <AlertCircle className="w-16 h-16" />
              <p>Failed to load image preview</p>
              <a
                href={result.source_url}
                target="_blank"
                rel="noopener noreferrer"
                className="btn btn-secondary flex items-center gap-2"
              >
                <ExternalLink className="w-4 h-4" />
                View on {result.source}
              </a>
            </div>
          ) : (
            <img
              src={result.download_url}
              alt={result.description || 'Image preview'}
              className={`max-w-full max-h-[60vh] object-contain ${isLoading ? 'opacity-0' : 'opacity-100'} transition-opacity`}
              onLoad={() => setIsLoading(false)}
              onError={() => {
                setIsLoading(false);
                setImageError(true);
              }}
            />
          )}
        </div>

        {/* Footer with metadata */}
        <div className="p-4 border-t border-gray-700 space-y-4">
          {/* Resolution info */}
          <div className="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
            <div>
              <span className="text-gray-500">Resolution</span>
              <p className="text-white font-medium">
                {result.width} x {result.height}
              </p>
            </div>
            <div>
              <span className="text-gray-500">Megapixels</span>
              <p className="text-white font-medium">{megapixels} MP</p>
            </div>
            <div>
              <span className="text-gray-500">Photographer</span>
              <p className="text-white font-medium truncate">
                {result.photographer_name || 'Unknown'}
              </p>
            </div>
            <div>
              <span className="text-gray-500">License</span>
              <p className="text-white font-medium truncate">{result.license_type}</p>
            </div>
          </div>

          {/* Description */}
          {result.description && (
            <p className="text-sm text-gray-400 line-clamp-2">{result.description}</p>
          )}

          {/* Actions */}
          <div className="flex items-center gap-4">
            {isDownloaded ? (
              <button disabled className="btn bg-green-600 text-white flex items-center gap-2 opacity-75">
                <Check className="w-4 h-4" />
                Downloaded
              </button>
            ) : (
              <button
                onClick={handleDownload}
                disabled={isDownloading}
                className="btn btn-primary flex items-center gap-2"
              >
                {isDownloading ? (
                  <>
                    <Loader2 className="w-4 h-4 animate-spin" />
                    Downloading...
                  </>
                ) : (
                  <>
                    <Download className="w-4 h-4" />
                    Download
                  </>
                )}
              </button>
            )}

            <a
              href={result.source_url}
              target="_blank"
              rel="noopener noreferrer"
              className="btn btn-secondary flex items-center gap-2"
            >
              <ExternalLink className="w-4 h-4" />
              View Source
            </a>

            {result.photographer_url && (
              <a
                href={result.photographer_url}
                target="_blank"
                rel="noopener noreferrer"
                className="btn btn-secondary flex items-center gap-2"
              >
                <ExternalLink className="w-4 h-4" />
                Photographer Profile
              </a>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
