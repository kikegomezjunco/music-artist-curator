import { useState, useCallback } from 'react';
import { clsx } from 'clsx';
import { ZoomIn, ZoomOut, ExternalLink } from 'lucide-react';
import type { Image } from '../../types';
import { convertFileSrc } from '@tauri-apps/api/core';

interface ImageViewerProps {
  image: Image;
  isAnimating?: 'left' | 'right' | null;
}

export function ImageViewer({ image, isAnimating }: ImageViewerProps) {
  const [isZoomed, setIsZoomed] = useState(false);
  const [imageError, setImageError] = useState(false);

  const imageSrc = image.local_path
    ? convertFileSrc(image.local_path)
    : image.thumbnail_path
    ? convertFileSrc(image.thumbnail_path)
    : '';

  const toggleZoom = useCallback(() => {
    setIsZoomed((prev) => !prev);
  }, []);

  const handleImageError = () => {
    setImageError(true);
  };

  const animationClass = isAnimating
    ? isAnimating === 'left'
      ? 'animate-slide-left'
      : 'animate-slide-right'
    : '';

  return (
    <div className="relative flex-1 flex items-center justify-center bg-gray-900 overflow-hidden">
      {/* Image Container */}
      <div
        className={clsx(
          'relative transition-transform duration-300',
          isZoomed ? 'scale-150 cursor-zoom-out' : 'cursor-zoom-in',
          animationClass
        )}
        onClick={toggleZoom}
      >
        {imageError ? (
          <div className="flex items-center justify-center w-full h-96 bg-gray-800 text-gray-400">
            <p>Failed to load image</p>
          </div>
        ) : (
          <img
            src={imageSrc}
            alt={`Image ${image.id}`}
            className="max-h-[calc(100vh-280px)] max-w-full object-contain"
            onError={handleImageError}
            draggable={false}
          />
        )}
      </div>

      {/* Zoom indicator */}
      <button
        onClick={(e) => {
          e.stopPropagation();
          toggleZoom();
        }}
        className="absolute top-4 right-4 p-2 bg-black/50 rounded-lg hover:bg-black/70 transition-colors"
      >
        {isZoomed ? (
          <ZoomOut className="w-5 h-5 text-white" />
        ) : (
          <ZoomIn className="w-5 h-5 text-white" />
        )}
      </button>

      {/* Source link */}
      {image.source_url && (
        <a
          href={image.source_url}
          target="_blank"
          rel="noopener noreferrer"
          onClick={(e) => e.stopPropagation()}
          className="absolute top-4 left-4 p-2 bg-black/50 rounded-lg hover:bg-black/70 transition-colors flex items-center gap-2 text-white text-sm"
        >
          <ExternalLink className="w-4 h-4" />
          View Original
        </a>
      )}

      {/* Swipe indicators */}
      <div className="absolute bottom-4 left-4 right-4 flex justify-between pointer-events-none">
        <div className="flex items-center gap-2 text-red-400">
          <span className="text-2xl">←</span>
          <span className="text-sm font-medium">Reject</span>
        </div>
        <div className="flex items-center gap-2 text-green-400">
          <span className="text-sm font-medium">Approve</span>
          <span className="text-2xl">→</span>
        </div>
      </div>
    </div>
  );
}
