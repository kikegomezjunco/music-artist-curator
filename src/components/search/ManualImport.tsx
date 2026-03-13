import { useState } from 'react';
import { Link, Loader2, AlertCircle, CheckCircle } from 'lucide-react';
import { importImageFromUrl } from '../../services/tauri';

interface ManualImportProps {
  artistId: number;
  artistSlug: string;
  onImported: () => void;
}

export function ManualImport({ artistId, artistSlug, onImported }: ManualImportProps) {
  const [url, setUrl] = useState('');
  const [photographerName, setPhotographerName] = useState('');
  const [licenseType, setLicenseType] = useState('');
  const [isImporting, setIsImporting] = useState(false);
  const [message, setMessage] = useState<{ type: 'success' | 'error'; text: string } | null>(null);

  const handleImport = async () => {
    if (!url.trim()) {
      setMessage({ type: 'error', text: 'Please enter an image URL' });
      return;
    }

    // Basic URL validation
    try {
      new URL(url);
    } catch {
      setMessage({ type: 'error', text: 'Please enter a valid URL' });
      return;
    }

    setIsImporting(true);
    setMessage(null);

    try {
      await importImageFromUrl(
        artistId,
        artistSlug,
        url.trim(),
        undefined,
        photographerName.trim() || undefined,
        licenseType.trim() || undefined
      );

      setMessage({ type: 'success', text: 'Image imported successfully!' });
      setUrl('');
      setPhotographerName('');
      setLicenseType('');
      onImported();
    } catch (error) {
      setMessage({
        type: 'error',
        text: error instanceof Error ? error.message : 'Failed to import image',
      });
    } finally {
      setIsImporting(false);
    }
  };

  return (
    <div className="card p-4">
      <h3 className="text-lg font-semibold text-gray-200 mb-4 flex items-center gap-2">
        <Link className="w-5 h-5" />
        Import from URL
      </h3>

      <div className="space-y-4">
        <div>
          <label className="block text-sm font-medium text-gray-300 mb-1">
            Image URL *
          </label>
          <input
            type="url"
            value={url}
            onChange={(e) => setUrl(e.target.value)}
            placeholder="https://example.com/image.jpg"
            className="input w-full"
            disabled={isImporting}
          />
          <p className="text-xs text-gray-500 mt-1">
            Direct link to an image file (JPG, PNG, WebP)
          </p>
        </div>

        <div>
          <label className="block text-sm font-medium text-gray-300 mb-1">
            Photographer / Source
          </label>
          <input
            type="text"
            value={photographerName}
            onChange={(e) => setPhotographerName(e.target.value)}
            placeholder="John Doe"
            className="input w-full"
            disabled={isImporting}
          />
        </div>

        <div>
          <label className="block text-sm font-medium text-gray-300 mb-1">
            License
          </label>
          <select
            value={licenseType}
            onChange={(e) => setLicenseType(e.target.value)}
            className="input w-full"
            disabled={isImporting}
          >
            <option value="">Select license...</option>
            <option value="CC0 Public Domain">CC0 Public Domain</option>
            <option value="CC BY 2.0">CC BY 2.0</option>
            <option value="CC BY-SA 2.0">CC BY-SA 2.0</option>
            <option value="CC BY 4.0">CC BY 4.0</option>
            <option value="CC BY-SA 4.0">CC BY-SA 4.0</option>
            <option value="Personal Use Only">Personal Use Only</option>
            <option value="Editorial Use Only">Editorial Use Only</option>
            <option value="Unknown - Verify Before Use">Unknown - Verify Before Use</option>
          </select>
          <p className="text-xs text-gray-500 mt-1">
            Please verify the license before using commercially
          </p>
        </div>

        {message && (
          <div
            className={`p-3 rounded-lg flex items-center gap-2 text-sm ${
              message.type === 'success'
                ? 'bg-green-900/30 text-green-300'
                : 'bg-red-900/30 text-red-300'
            }`}
          >
            {message.type === 'success' ? (
              <CheckCircle className="w-4 h-4" />
            ) : (
              <AlertCircle className="w-4 h-4" />
            )}
            {message.text}
          </div>
        )}

        <button
          onClick={handleImport}
          disabled={isImporting || !url.trim()}
          className="btn btn-primary w-full flex items-center justify-center gap-2"
        >
          {isImporting ? (
            <>
              <Loader2 className="w-4 h-4 animate-spin" />
              Importing...
            </>
          ) : (
            <>
              <Link className="w-4 h-4" />
              Import Image
            </>
          )}
        </button>
      </div>
    </div>
  );
}
