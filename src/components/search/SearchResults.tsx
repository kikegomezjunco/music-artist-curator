import { useState } from 'react';
import { Download, Check, ExternalLink, Loader2, ZoomIn } from 'lucide-react';
import type { SearchResult } from '../../types';
import { ImagePreviewModal } from './ImagePreviewModal';

interface SearchResultsProps {
  results: Record<string, SearchResult[]>;
  onDownload: (result: SearchResult) => Promise<void>;
  downloadedIds: Set<string>;
}

interface ResultCardProps {
  result: SearchResult;
  onDownload: () => void;
  onPreview: () => void;
  isDownloaded: boolean;
  isDownloading: boolean;
}

type QualityLevel = 'low' | 'medium' | 'high' | 'ultra';

function getQualityLevel(width: number, height: number): QualityLevel {
  const megapixels = (width * height) / 1_000_000;
  if (megapixels >= 8) return 'ultra';     // 4K+
  if (megapixels >= 2) return 'high';       // Full HD+
  if (megapixels >= 0.9) return 'medium';   // HD
  return 'low';
}

function getQualityBadge(level: QualityLevel): { color: string; label: string } {
  switch (level) {
    case 'ultra': return { color: 'bg-purple-600', label: '4K+' };
    case 'high': return { color: 'bg-green-600', label: 'HD' };
    case 'medium': return { color: 'bg-yellow-600', label: 'SD' };
    case 'low': return { color: 'bg-red-600', label: 'Low' };
  }
}

function ResultCard({ result, onDownload, onPreview, isDownloaded, isDownloading }: ResultCardProps) {
  const qualityLevel = getQualityLevel(result.width, result.height);
  const qualityBadge = getQualityBadge(qualityLevel);

  return (
    <div className="card overflow-hidden group cursor-pointer" onClick={onPreview}>
      {/* Thumbnail */}
      <div className="relative aspect-video bg-gray-800">
        <img
          src={result.thumbnail_url}
          alt={result.description || 'Image'}
          className="w-full h-full object-cover"
          loading="lazy"
        />

        {/* Overlay */}
        <div className="absolute inset-0 bg-black/0 group-hover:bg-black/50 transition-colors flex items-center justify-center opacity-0 group-hover:opacity-100">
          <div className="flex gap-2">
            <button
              onClick={(e) => {
                e.stopPropagation();
                onPreview();
              }}
              className="p-2 bg-gray-700 hover:bg-gray-600 rounded-lg transition-colors"
              title="Preview"
            >
              <ZoomIn className="w-5 h-5 text-white" />
            </button>
            {isDownloaded ? (
              <div className="p-2 bg-green-600 rounded-lg">
                <Check className="w-5 h-5 text-white" />
              </div>
            ) : (
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  onDownload();
                }}
                disabled={isDownloading}
                className="p-2 bg-primary-600 hover:bg-primary-700 rounded-lg transition-colors"
                title="Download"
              >
                {isDownloading ? (
                  <Loader2 className="w-5 h-5 text-white animate-spin" />
                ) : (
                  <Download className="w-5 h-5 text-white" />
                )}
              </button>
            )}
            <a
              href={result.source_url}
              target="_blank"
              rel="noopener noreferrer"
              onClick={(e) => e.stopPropagation()}
              className="p-2 bg-gray-700 hover:bg-gray-600 rounded-lg transition-colors"
              title="View source"
            >
              <ExternalLink className="w-5 h-5 text-white" />
            </a>
          </div>
        </div>

        {/* Source badge */}
        <div className="absolute top-2 left-2">
          <span className="px-2 py-1 bg-black/70 text-white text-xs rounded capitalize">
            {result.source.replace('_', ' ')}
          </span>
        </div>

        {/* Quality badge */}
        <div className="absolute top-2 right-2">
          <span className={`px-2 py-1 ${qualityBadge.color} text-white text-xs rounded font-medium`}>
            {qualityBadge.label}
          </span>
        </div>
      </div>

      {/* Info */}
      <div className="p-3">
        <div className="flex items-center justify-between text-sm">
          <span className="text-gray-400 font-medium">
            {result.width} x {result.height}
          </span>
          <span className="text-gray-500 truncate max-w-[120px]">
            {result.photographer_name || 'Unknown'}
          </span>
        </div>
        <p className="text-xs text-gray-500 mt-1 truncate">
          {result.license_type}
        </p>
      </div>
    </div>
  );
}

export function SearchResults({ results, onDownload, downloadedIds }: SearchResultsProps) {
  const [downloadingIds, setDownloadingIds] = useState<Set<string>>(new Set());
  const [previewResult, setPreviewResult] = useState<SearchResult | null>(null);

  const handleDownload = async (result: SearchResult) => {
    const id = `${result.source}-${result.source_id}`;
    setDownloadingIds((prev) => new Set(prev).add(id));

    try {
      await onDownload(result);
    } finally {
      setDownloadingIds((prev) => {
        const next = new Set(prev);
        next.delete(id);
        return next;
      });
    }
  };

  // Flatten and deduplicate results
  const allResults = Object.entries(results).flatMap(([source, items]) =>
    items.map((item) => ({ ...item, source }))
  );

  // Calculate total count
  const totalCount = allResults.length;
  const totalHighQuality = allResults.filter(
    (r) => getQualityLevel(r.width, r.height) === 'high' || getQualityLevel(r.width, r.height) === 'ultra'
  ).length;

  if (allResults.length === 0) {
    return (
      <div className="text-center py-12 text-gray-400">
        <p>No results found. Try a different search query.</p>
      </div>
    );
  }

  // Group by source
  const groupedResults = Object.entries(results);

  // Sort sources by result count (most results first)
  groupedResults.sort((a, b) => b[1].length - a[1].length);

  return (
    <div className="space-y-8">
      {/* Summary */}
      <div className="flex items-center gap-4 text-sm text-gray-400">
        <span>
          <span className="text-white font-medium">{totalCount}</span> images found
        </span>
        <span className="text-gray-600">|</span>
        <span>
          <span className="text-green-400 font-medium">{totalHighQuality}</span> high quality (HD+)
        </span>
      </div>

      {groupedResults.map(([source, items]) => {
        const highQualityCount = items.filter(
          (r) => getQualityLevel(r.width, r.height) === 'high' || getQualityLevel(r.width, r.height) === 'ultra'
        ).length;

        return (
          <div key={source}>
            <h3 className="text-lg font-medium text-gray-200 capitalize mb-4 flex items-center gap-2">
              {source.replace('_', ' ')}
              <span className="text-sm text-gray-500">
                ({items.length} results, {highQualityCount} HD+)
              </span>
            </h3>
            <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-4">
              {items.map((result) => {
                const id = `${result.source}-${result.source_id}`;
                return (
                  <ResultCard
                    key={id}
                    result={result}
                    onDownload={() => handleDownload(result)}
                    onPreview={() => setPreviewResult(result)}
                    isDownloaded={downloadedIds.has(id)}
                    isDownloading={downloadingIds.has(id)}
                  />
                );
              })}
            </div>
          </div>
        );
      })}

      {/* Preview Modal */}
      {previewResult && (
        <ImagePreviewModal
          result={previewResult}
          onClose={() => setPreviewResult(null)}
          onDownload={() => handleDownload(previewResult)}
          isDownloaded={downloadedIds.has(`${previewResult.source}-${previewResult.source_id}`)}
        />
      )}
    </div>
  );
}
