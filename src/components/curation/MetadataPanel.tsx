import { Camera, User, Scale, FileImage, Copyright } from 'lucide-react';
import type { Image } from '../../types';

interface MetadataPanelProps {
  image: Image;
}

function formatFileSize(bytes: number | null): string {
  if (!bytes) return 'Unknown';
  const mb = bytes / (1024 * 1024);
  return `${mb.toFixed(2)} MB`;
}

function getMegapixels(width: number, height: number): string {
  const mp = (width * height) / 1_000_000;
  return `${mp.toFixed(1)} MP`;
}

export function MetadataPanel({ image }: MetadataPanelProps) {
  return (
    <div className="bg-gray-800 border-t border-gray-700 px-6 py-4">
      <div className="flex flex-wrap items-center gap-6 text-sm text-gray-300">
        {/* Photographer */}
        {image.photographer_name && (
          <div className="flex items-center gap-2">
            <User className="w-4 h-4 text-gray-500" />
            <span>
              {image.photographer_url ? (
                <a
                  href={image.photographer_url}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-primary-400 hover:text-primary-300"
                >
                  {image.photographer_name}
                </a>
              ) : (
                image.photographer_name
              )}
            </span>
          </div>
        )}

        {/* Source */}
        <div className="flex items-center gap-2">
          <Camera className="w-4 h-4 text-gray-500" />
          <span className="capitalize">{image.source}</span>
        </div>

        {/* Resolution */}
        <div className="flex items-center gap-2">
          <Scale className="w-4 h-4 text-gray-500" />
          <span>
            {image.width} x {image.height} ({getMegapixels(image.width, image.height)})
          </span>
        </div>

        {/* File size */}
        {image.file_size && (
          <div className="flex items-center gap-2">
            <FileImage className="w-4 h-4 text-gray-500" />
            <span>{formatFileSize(image.file_size)}</span>
          </div>
        )}

        {/* License */}
        {image.license_type && (
          <div className="flex items-center gap-2">
            <Copyright className="w-4 h-4 text-gray-500" />
            <span>{image.license_type}</span>
          </div>
        )}
      </div>
    </div>
  );
}
