import { useState, useEffect } from 'react';
import { X, TrendingUp, Plus, Check, AlertCircle } from 'lucide-react';
import { Spinner } from '../common/Spinner';
import {
  getTopUncuratedArtists,
  createArtist,
  type TopArtistInfo,
} from '../../services/tauri';

interface TopArtistsModalProps {
  isOpen: boolean;
  onClose: () => void;
  onArtistsAdded: () => void;
}

export function TopArtistsModal({ isOpen, onClose, onArtistsAdded }: TopArtistsModalProps) {
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState('');
  const [artists, setArtists] = useState<TopArtistInfo[]>([]);
  const [selectedArtists, setSelectedArtists] = useState<Set<string>>(new Set());
  const [addingArtists, setAddingArtists] = useState(false);
  const [addedCount, setAddedCount] = useState(0);

  useEffect(() => {
    if (isOpen) {
      loadTopArtists();
    }
  }, [isOpen]);

  const loadTopArtists = async () => {
    setIsLoading(true);
    setError('');
    setArtists([]);
    setSelectedArtists(new Set());
    setAddedCount(0);

    try {
      const topArtists = await getTopUncuratedArtists(50);
      setArtists(topArtists);
      // Pre-select all artists
      setSelectedArtists(new Set(topArtists.map(a => a.name)));
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to load top artists';
      setError(message);
    } finally {
      setIsLoading(false);
    }
  };

  const toggleArtist = (name: string) => {
    const newSelected = new Set(selectedArtists);
    if (newSelected.has(name)) {
      newSelected.delete(name);
    } else {
      newSelected.add(name);
    }
    setSelectedArtists(newSelected);
  };

  const selectAll = () => {
    setSelectedArtists(new Set(artists.map(a => a.name)));
  };

  const selectNone = () => {
    setSelectedArtists(new Set());
  };

  const handleAddSelected = async () => {
    if (selectedArtists.size === 0) return;

    setAddingArtists(true);
    setAddedCount(0);

    const artistsToAdd = artists.filter(a => selectedArtists.has(a.name));

    for (const artist of artistsToAdd) {
      try {
        await createArtist(
          artist.name,
          artist.spotify_id || undefined,
          undefined, // MusicBrainz ID - we don't have it from Spotify
          artist.popularity
        );
        setAddedCount(c => c + 1);
      } catch (err) {
        console.error(`Failed to add ${artist.name}:`, err);
      }
    }

    setAddingArtists(false);
    onArtistsAdded();
    onClose();
  };

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
      <div className="card w-full max-w-3xl mx-4 max-h-[80vh] flex flex-col">
        {/* Header */}
        <div className="flex items-center justify-between p-4 border-b border-gray-200 dark:border-gray-700">
          <div className="flex items-center gap-2">
            <TrendingUp className="w-5 h-5 text-blue-500" />
            <h2 className="text-lg font-semibold text-gray-900 dark:text-white">
              Top 50 Uncurated Artists
            </h2>
          </div>
          <button
            onClick={onClose}
            className="p-1 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors"
          >
            <X className="w-5 h-5 text-gray-500" />
          </button>
        </div>

        {/* Content */}
        <div className="flex-1 overflow-y-auto p-4">
          {isLoading && (
            <div className="flex flex-col items-center justify-center py-12">
              <Spinner size="lg" />
              <p className="mt-4 text-gray-500 dark:text-gray-400">
                Fetching top artists from Spotify...
              </p>
            </div>
          )}

          {error && (
            <div className="bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg p-4">
              <div className="flex items-center gap-2 text-red-700 dark:text-red-300">
                <AlertCircle className="w-5 h-5" />
                <span className="font-medium">Error</span>
              </div>
              <p className="mt-2 text-sm text-red-600 dark:text-red-400">{error}</p>
              {error.includes('Spotify') && (
                <p className="mt-2 text-sm text-gray-600 dark:text-gray-400">
                  Configure your Spotify API credentials in Settings first.
                </p>
              )}
            </div>
          )}

          {!isLoading && !error && artists.length > 0 && (
            <>
              {/* Selection controls */}
              <div className="flex items-center justify-between mb-4">
                <div className="text-sm text-gray-600 dark:text-gray-400">
                  {selectedArtists.size} of {artists.length} selected
                </div>
                <div className="flex gap-2">
                  <button
                    onClick={selectAll}
                    className="text-sm text-blue-600 dark:text-blue-400 hover:underline"
                  >
                    Select all
                  </button>
                  <span className="text-gray-400">|</span>
                  <button
                    onClick={selectNone}
                    className="text-sm text-blue-600 dark:text-blue-400 hover:underline"
                  >
                    Select none
                  </button>
                </div>
              </div>

              {/* Artist list */}
              <div className="space-y-2">
                {artists.map((artist, index) => (
                  <div
                    key={artist.name}
                    onClick={() => toggleArtist(artist.name)}
                    className={`flex items-center gap-3 p-3 rounded-lg border cursor-pointer transition-colors ${
                      selectedArtists.has(artist.name)
                        ? 'bg-blue-50 dark:bg-blue-900/20 border-blue-300 dark:border-blue-700'
                        : 'bg-white dark:bg-gray-800 border-gray-200 dark:border-gray-700 hover:border-gray-300 dark:hover:border-gray-600'
                    }`}
                  >
                    {/* Rank */}
                    <span className="w-6 text-sm font-medium text-gray-500 dark:text-gray-400">
                      {index + 1}
                    </span>

                    {/* Checkbox */}
                    <div
                      className={`w-5 h-5 rounded flex items-center justify-center ${
                        selectedArtists.has(artist.name)
                          ? 'bg-blue-500 text-white'
                          : 'border-2 border-gray-300 dark:border-gray-600'
                      }`}
                    >
                      {selectedArtists.has(artist.name) && <Check className="w-3 h-3" />}
                    </div>

                    {/* Artist image */}
                    {artist.image_url ? (
                      <img
                        src={artist.image_url}
                        alt={artist.name}
                        className="w-10 h-10 rounded-full object-cover"
                      />
                    ) : (
                      <div className="w-10 h-10 rounded-full bg-gray-200 dark:bg-gray-700 flex items-center justify-center">
                        <span className="text-lg font-bold text-gray-400">
                          {artist.name.charAt(0)}
                        </span>
                      </div>
                    )}

                    {/* Artist info */}
                    <div className="flex-1 min-w-0">
                      <div className="font-medium text-gray-900 dark:text-white truncate">
                        {artist.name}
                      </div>
                      <div className="text-sm text-gray-500 dark:text-gray-400">
                        {(artist.followers / 1000000).toFixed(1)}M followers
                      </div>
                    </div>

                    {/* Popularity */}
                    <div className="flex items-center gap-1">
                      <div className="w-16 h-2 bg-gray-200 dark:bg-gray-700 rounded-full overflow-hidden">
                        <div
                          className="h-full bg-green-500 rounded-full"
                          style={{ width: `${artist.popularity}%` }}
                        />
                      </div>
                      <span className="text-xs text-gray-500 dark:text-gray-400 w-8">
                        {artist.popularity}
                      </span>
                    </div>
                  </div>
                ))}
              </div>
            </>
          )}

          {!isLoading && !error && artists.length === 0 && (
            <div className="text-center py-12 text-gray-500 dark:text-gray-400">
              No uncurated artists found. You may have already added the top artists!
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="flex items-center justify-between p-4 border-t border-gray-200 dark:border-gray-700">
          <div className="text-sm text-gray-600 dark:text-gray-400">
            {addingArtists && (
              <span>Adding artists... {addedCount} / {selectedArtists.size}</span>
            )}
          </div>
          <div className="flex gap-3">
            <button
              onClick={onClose}
              className="btn btn-secondary"
              disabled={addingArtists}
            >
              Cancel
            </button>
            <button
              onClick={handleAddSelected}
              className="btn btn-primary flex items-center gap-2"
              disabled={addingArtists || selectedArtists.size === 0}
            >
              {addingArtists ? (
                <Spinner size="sm" />
              ) : (
                <Plus className="w-4 h-4" />
              )}
              Add {selectedArtists.size} Artists
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
