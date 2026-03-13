import { useState, useEffect } from 'react';
import { Search, Loader2 } from 'lucide-react';
import type { RateLimitStatus } from '../../types';

interface SearchFormProps {
  onSearch: (query: string, sources: string[]) => Promise<void>;
  isLoading: boolean;
  rateLimits: RateLimitStatus;
  defaultQuery?: string;
}

const SOURCES = [
  { id: 'unsplash', name: 'Unsplash', color: 'bg-gray-800' },
  { id: 'pexels', name: 'Pexels', color: 'bg-green-600' },
  { id: 'flickr', name: 'Flickr CC', color: 'bg-pink-600' },
  { id: 'wikimedia', name: 'Wikimedia', color: 'bg-blue-600' },
  { id: 'musicbrainz', name: 'MusicBrainz', color: 'bg-orange-600' },
  { id: 'google', name: 'Google CC', color: 'bg-red-600' },
  { id: 'fanart_tv', name: 'Fanart.tv', color: 'bg-purple-600' },
  { id: 'theaudiodb', name: 'AudioDB', color: 'bg-cyan-600' },
  { id: 'muzooka', name: 'Muzooka', color: 'bg-indigo-600' },
  { id: 'discogs', name: 'Discogs', color: 'bg-amber-600' },
];

export function SearchForm({ onSearch, isLoading, rateLimits, defaultQuery = '' }: SearchFormProps) {
  const [query, setQuery] = useState(defaultQuery);

  // Update query when defaultQuery changes (e.g., when navigating to a different artist)
  useEffect(() => {
    if (defaultQuery) {
      setQuery(defaultQuery);
    }
  }, [defaultQuery]);
  const [selectedSources, setSelectedSources] = useState<string[]>(['unsplash', 'pexels', 'flickr', 'wikimedia', 'musicbrainz', 'google', 'fanart_tv', 'theaudiodb', 'muzooka', 'discogs']);

  const toggleSource = (sourceId: string) => {
    setSelectedSources((prev) =>
      prev.includes(sourceId)
        ? prev.filter((s) => s !== sourceId)
        : [...prev, sourceId]
    );
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!query.trim() || selectedSources.length === 0) return;
    await onSearch(query.trim(), selectedSources);
  };

  return (
    <form onSubmit={handleSubmit} className="space-y-4">
      {/* Search input */}
      <div className="relative">
        <Search className="absolute left-4 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-400" />
        <input
          type="text"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search for images..."
          className="input pl-12 pr-4 py-3 text-lg"
          disabled={isLoading}
        />
      </div>

      {/* Source selection */}
      <div className="flex flex-wrap gap-3">
        {SOURCES.map((source) => {
          const isSelected = selectedSources.includes(source.id);
          const limit = rateLimits[source.id];
          const remaining = limit ? limit[0] : 0;
          const total = limit ? limit[1] : 0;
          const isExhausted = limit && remaining === 0;

          return (
            <button
              key={source.id}
              type="button"
              onClick={() => toggleSource(source.id)}
              disabled={isExhausted}
              className={`
                px-4 py-2 rounded-lg font-medium transition-all
                ${isSelected && !isExhausted
                  ? `${source.color} text-white ring-2 ring-offset-2 ring-offset-gray-900 ring-white/50`
                  : 'bg-gray-700 text-gray-300 hover:bg-gray-600'
                }
                ${isExhausted ? 'opacity-50 cursor-not-allowed' : ''}
              `}
            >
              <span>{source.name}</span>
              {limit && (
                <span className="ml-2 text-xs opacity-75">
                  ({remaining}/{total})
                </span>
              )}
            </button>
          );
        })}
      </div>

      {/* Search button */}
      <button
        type="submit"
        disabled={isLoading || !query.trim() || selectedSources.length === 0}
        className="btn btn-primary w-full py-3 flex items-center justify-center gap-2"
      >
        {isLoading ? (
          <>
            <Loader2 className="w-5 h-5 animate-spin" />
            Searching...
          </>
        ) : (
          <>
            <Search className="w-5 h-5" />
            Search Images
          </>
        )}
      </button>
    </form>
  );
}
