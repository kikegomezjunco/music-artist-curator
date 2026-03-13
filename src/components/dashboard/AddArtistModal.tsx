import { useState, useEffect, useCallback } from 'react';
import { X, Search, Check, AlertCircle } from 'lucide-react';
import { Spinner } from '../common/Spinner';
import { lookupArtist, type ArtistLookupResult } from '../../services/tauri';

interface AddArtistModalProps {
  isOpen: boolean;
  onClose: () => void;
  onAdd: (name: string, spotifyId?: string, musicbrainzId?: string) => Promise<void>;
}

// Debounce hook
function useDebounce<T>(value: T, delay: number): T {
  const [debouncedValue, setDebouncedValue] = useState<T>(value);

  useEffect(() => {
    const handler = setTimeout(() => {
      setDebouncedValue(value);
    }, delay);

    return () => {
      clearTimeout(handler);
    };
  }, [value, delay]);

  return debouncedValue;
}

export function AddArtistModal({ isOpen, onClose, onAdd }: AddArtistModalProps) {
  const [name, setName] = useState('');
  const [spotifyId, setSpotifyId] = useState('');
  const [musicbrainzId, setMusicbrainzId] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [isLookingUp, setIsLookingUp] = useState(false);
  const [error, setError] = useState('');
  const [lookupResult, setLookupResult] = useState<ArtistLookupResult | null>(null);

  const debouncedName = useDebounce(name, 500);

  // Auto-lookup artist when name changes
  const lookupArtistInfo = useCallback(async (artistName: string) => {
    if (!artistName.trim() || artistName.length < 2) {
      setLookupResult(null);
      return;
    }

    setIsLookingUp(true);
    try {
      const result = await lookupArtist(artistName.trim());
      setLookupResult(result);

      // Auto-fill the IDs if found
      if (result.spotify_id) {
        setSpotifyId(result.spotify_id);
      }
      if (result.musicbrainz_id) {
        setMusicbrainzId(result.musicbrainz_id);
      }
    } catch (err) {
      console.error('Lookup failed:', err);
      // Don't show error - just means lookup failed
    } finally {
      setIsLookingUp(false);
    }
  }, []);

  useEffect(() => {
    if (debouncedName) {
      lookupArtistInfo(debouncedName);
    }
  }, [debouncedName, lookupArtistInfo]);

  // Reset state when modal closes
  useEffect(() => {
    if (!isOpen) {
      setName('');
      setSpotifyId('');
      setMusicbrainzId('');
      setError('');
      setLookupResult(null);
    }
  }, [isOpen]);

  if (!isOpen) return null;

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();

    if (!name.trim()) {
      setError('Artist name is required');
      return;
    }

    setIsLoading(true);
    setError('');

    try {
      await onAdd(
        name.trim(),
        spotifyId.trim() || undefined,
        musicbrainzId.trim() || undefined
      );
      onClose();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to add artist');
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
      <div className="card w-full max-w-lg mx-4">
        {/* Header */}
        <div className="flex items-center justify-between p-4 border-b border-gray-200 dark:border-gray-700">
          <h2 className="text-lg font-semibold text-gray-900 dark:text-white">
            Add New Artist
          </h2>
          <button
            onClick={onClose}
            className="p-1 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors"
          >
            <X className="w-5 h-5 text-gray-500" />
          </button>
        </div>

        {/* Form */}
        <form onSubmit={handleSubmit} className="p-4 space-y-4">
          {error && (
            <div className="p-3 bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-300 rounded-lg text-sm">
              {error}
            </div>
          )}

          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
              Artist Name *
            </label>
            <div className="relative">
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="e.g., Taylor Swift"
                className="input pr-10"
                autoFocus
              />
              {isLookingUp && (
                <div className="absolute right-3 top-1/2 -translate-y-1/2">
                  <Spinner size="sm" />
                </div>
              )}
              {!isLookingUp && lookupResult && (lookupResult.spotify_id || lookupResult.musicbrainz_id) && (
                <div className="absolute right-3 top-1/2 -translate-y-1/2">
                  <Check className="w-5 h-5 text-green-500" />
                </div>
              )}
            </div>
          </div>

          {/* Lookup Results */}
          {lookupResult && (lookupResult.spotify_id || lookupResult.musicbrainz_id) && (
            <div className="bg-green-50 dark:bg-green-900/20 border border-green-200 dark:border-green-800 rounded-lg p-3 space-y-2">
              <div className="flex items-center gap-2 text-green-700 dark:text-green-300 text-sm font-medium">
                <Check className="w-4 h-4" />
                Artist found!
              </div>
              <div className="text-sm text-gray-600 dark:text-gray-400 space-y-1">
                {lookupResult.spotify_name && (
                  <div className="flex items-center gap-2">
                    <span className="font-medium">Spotify:</span>
                    <span>{lookupResult.spotify_name}</span>
                    {lookupResult.spotify_popularity && (
                      <span className="text-xs bg-gray-200 dark:bg-gray-700 px-2 py-0.5 rounded">
                        Popularity: {lookupResult.spotify_popularity}
                      </span>
                    )}
                    {lookupResult.spotify_followers && (
                      <span className="text-xs bg-gray-200 dark:bg-gray-700 px-2 py-0.5 rounded">
                        {(lookupResult.spotify_followers / 1000000).toFixed(1)}M followers
                      </span>
                    )}
                  </div>
                )}
                {lookupResult.musicbrainz_name && (
                  <div className="flex items-center gap-2">
                    <span className="font-medium">MusicBrainz:</span>
                    <span>{lookupResult.musicbrainz_name}</span>
                  </div>
                )}
              </div>
            </div>
          )}

          {/* No results warning */}
          {lookupResult && !lookupResult.spotify_id && !lookupResult.musicbrainz_id && name.length >= 2 && (
            <div className="bg-yellow-50 dark:bg-yellow-900/20 border border-yellow-200 dark:border-yellow-800 rounded-lg p-3">
              <div className="flex items-center gap-2 text-yellow-700 dark:text-yellow-300 text-sm">
                <AlertCircle className="w-4 h-4" />
                <span>No matching artist found. You can still add manually.</span>
              </div>
            </div>
          )}

          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
              Spotify ID
              <span className="text-xs text-gray-500 ml-2">(auto-detected)</span>
            </label>
            <input
              type="text"
              value={spotifyId}
              onChange={(e) => setSpotifyId(e.target.value)}
              placeholder="e.g., 06HL4z0CvFAxyc27GXpf02"
              className="input"
            />
          </div>

          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
              MusicBrainz ID
              <span className="text-xs text-gray-500 ml-2">(auto-detected)</span>
            </label>
            <input
              type="text"
              value={musicbrainzId}
              onChange={(e) => setMusicbrainzId(e.target.value)}
              placeholder="e.g., 20244d07-534f-4eff-b4d4-930878889970"
              className="input"
            />
          </div>

          <div className="flex justify-end gap-3 pt-4">
            <button
              type="button"
              onClick={onClose}
              className="btn btn-secondary"
              disabled={isLoading}
            >
              Cancel
            </button>
            <button
              type="submit"
              className="btn btn-primary flex items-center gap-2"
              disabled={isLoading}
            >
              {isLoading && <Spinner size="sm" />}
              Add Artist
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
