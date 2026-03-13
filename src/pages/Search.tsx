import { useEffect, useState, useCallback } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { ArrowLeft } from 'lucide-react';
import { SearchForm } from '../components/search/SearchForm';
import { SearchResults } from '../components/search/SearchResults';
import { Spinner } from '../components/common/Spinner';
import { useAppStore } from '../stores/appStore';
import {
  getArtistBySlug,
  searchUnsplash,
  searchPexels,
  searchFlickr,
  searchWikimedia,
  searchFlickrMusicArtist,
  searchWikimediaMusicArtist,
  searchMusicbrainz,
  searchGoogleImages,
  searchGoogleMusicArtist,
  searchFanartTv,
  searchTheAudioDB,
  searchMuzooka,
  searchDiscogs,
  downloadSearchResult,
  getRateLimitStatus,
} from '../services/tauri';
import { ManualImport } from '../components/search/ManualImport';
import type { SearchResult } from '../types';

export function Search() {
  const { slug } = useParams<{ slug: string }>();
  const navigate = useNavigate();
  const {
    currentArtist,
    setCurrentArtist,
    searchResults,
    setSearchResults,
    clearSearchResults,
    rateLimits,
    setRateLimits,
  } = useAppStore();

  const [isLoading, setIsLoading] = useState(false);
  const [isInitialLoading, setIsInitialLoading] = useState(true);
  const [downloadedIds, setDownloadedIds] = useState<Set<string>>(new Set());
  const [error, setError] = useState('');
  const [downloadError, setDownloadError] = useState('');

  useEffect(() => {
    const loadData = async () => {
      if (!slug) return;

      try {
        const artist = await getArtistBySlug(slug);
        if (!artist) {
          navigate('/');
          return;
        }

        setCurrentArtist(artist);

        // Load rate limits
        const limits = await getRateLimitStatus();
        setRateLimits(limits);
      } catch (error) {
        console.error('Failed to load search data:', error);
      } finally {
        setIsInitialLoading(false);
      }
    };

    loadData();

    // Clear search results when leaving
    return () => {
      clearSearchResults();
    };
  }, [slug, navigate, setCurrentArtist, setRateLimits, clearSearchResults]);

  const handleSearch = useCallback(
    async (query: string, sources: string[]) => {
      setIsLoading(true);
      setError('');
      clearSearchResults();

      const results: Record<string, SearchResult[]> = {};

      try {
        // Search each source in parallel
        const searches = sources.map(async (source) => {
          try {
            let sourceResults: SearchResult[] = [];

            switch (source) {
              case 'unsplash':
                sourceResults = await searchUnsplash(query);
                break;
              case 'pexels':
                sourceResults = await searchPexels(query);
                break;
              case 'flickr':
                // Use enhanced music artist search if the query matches the current artist
                if (currentArtist && query.toLowerCase().includes(currentArtist.name.toLowerCase())) {
                  sourceResults = await searchFlickrMusicArtist(currentArtist.name);
                } else {
                  sourceResults = await searchFlickr(query);
                }
                break;
              case 'wikimedia':
                // Use enhanced music artist search if the query matches the current artist
                if (currentArtist && query.toLowerCase().includes(currentArtist.name.toLowerCase())) {
                  sourceResults = await searchWikimediaMusicArtist(currentArtist.name);
                } else {
                  sourceResults = await searchWikimedia(query);
                }
                break;
              case 'musicbrainz':
                // MusicBrainz is specifically for music artists
                sourceResults = await searchMusicbrainz(currentArtist?.name || query);
                break;
              case 'google':
                // Use enhanced music artist search if the query matches the current artist
                if (currentArtist && query.toLowerCase().includes(currentArtist.name.toLowerCase())) {
                  sourceResults = await searchGoogleMusicArtist(currentArtist.name);
                } else {
                  sourceResults = await searchGoogleImages(query);
                }
                break;
              case 'fanart_tv':
                // Fanart.tv is specifically for music artists
                sourceResults = await searchFanartTv(currentArtist?.name || query);
                break;
              case 'theaudiodb':
                // TheAudioDB is specifically for music artists
                sourceResults = await searchTheAudioDB(currentArtist?.name || query);
                break;
              case 'muzooka':
                // Muzooka is specifically for music artists - high quality photos
                sourceResults = await searchMuzooka(currentArtist?.name || query);
                break;
              case 'discogs':
                // Discogs has artist images from releases
                sourceResults = await searchDiscogs(currentArtist?.name || query);
                break;
            }

            return { source, results: sourceResults };
          } catch (err) {
            console.error(`Search failed for ${source}:`, err);
            return { source, results: [], error: err };
          }
        });

        const searchResults = await Promise.all(searches);

        for (const { source, results: sourceResults } of searchResults) {
          if (sourceResults.length > 0) {
            results[source] = sourceResults;
          }
        }

        setSearchResults(results);

        // Refresh rate limits
        const limits = await getRateLimitStatus();
        setRateLimits(limits);

        if (Object.keys(results).length === 0) {
          setError('No results found. Try a different search query or check your API keys in Settings.');
        }
      } catch (err) {
        setError(err instanceof Error ? err.message : 'Search failed');
      } finally {
        setIsLoading(false);
      }
    },
    [clearSearchResults, setSearchResults, setRateLimits]
  );

  const handleDownload = useCallback(
    async (result: SearchResult) => {
      if (!currentArtist) return;

      setDownloadError('');
      try {
        await downloadSearchResult(currentArtist.id, currentArtist.slug, result);
        setDownloadedIds((prev) => new Set(prev).add(`${result.source}-${result.source_id}`));
      } catch (err) {
        const errorMsg = err instanceof Error ? err.message : String(err);
        console.error('Download failed:', errorMsg);
        setDownloadError(`Download failed: ${errorMsg}`);
      }
    },
    [currentArtist]
  );

  if (isInitialLoading) {
    return (
      <div className="min-h-screen bg-gray-900 flex items-center justify-center">
        <Spinner size="lg" />
      </div>
    );
  }

  if (!currentArtist) {
    return null;
  }

  const totalResults = Object.values(searchResults).reduce(
    (sum, results) => sum + results.length,
    0
  );

  return (
    <div className="min-h-screen bg-gray-900">
      {/* Header */}
      <header className="bg-gray-800 border-b border-gray-700 px-4 py-3 flex items-center gap-4">
        <button
          onClick={() => navigate(`/artist/${slug}`)}
          className="p-2 hover:bg-gray-700 rounded-lg transition-colors"
        >
          <ArrowLeft className="w-5 h-5 text-gray-400" />
        </button>
        <div>
          <h1 className="text-xl font-bold text-white">Search Images</h1>
          <p className="text-sm text-gray-400">{currentArtist.name}</p>
        </div>
      </header>

      {/* Main content */}
      <main className="max-w-6xl mx-auto px-4 py-8">
        {/* Search form */}
        <div className="card p-6 mb-8">
          <SearchForm
            onSearch={handleSearch}
            isLoading={isLoading}
            rateLimits={rateLimits}
            defaultQuery={currentArtist.name}
          />
        </div>

        {/* Error message */}
        {error && (
          <div className="mb-8 p-4 bg-red-900/30 border border-red-700 rounded-lg text-red-300">
            {error}
          </div>
        )}

        {/* Download error message */}
        {downloadError && (
          <div className="mb-8 p-4 bg-yellow-900/30 border border-yellow-700 rounded-lg text-yellow-300">
            {downloadError}
          </div>
        )}

        {/* Results */}
        {isLoading ? (
          <div className="flex flex-col items-center justify-center py-12">
            <Spinner size="lg" />
            <p className="mt-4 text-gray-400">Searching for images...</p>
          </div>
        ) : totalResults > 0 ? (
          <div>
            <div className="flex items-center justify-between mb-6">
              <h2 className="text-lg font-semibold text-white">
                Search Results ({totalResults})
              </h2>
              <p className="text-sm text-gray-400">
                {downloadedIds.size} downloaded
              </p>
            </div>
            <SearchResults
              results={searchResults}
              onDownload={handleDownload}
              downloadedIds={downloadedIds}
            />
          </div>
        ) : (
          <div className="text-center py-12 text-gray-400">
            <p>Search for "{currentArtist.name}" to find images from multiple sources.</p>
            <p className="mt-2 text-sm">
              Tip: Try variations like "{currentArtist.name} concert" or "{currentArtist.name} live"
            </p>
          </div>
        )}

        {/* Manual Import Section */}
        <div className="mt-8">
          <ManualImport
            artistId={currentArtist.id}
            artistSlug={currentArtist.slug}
            onImported={() => {
              // Just increment downloaded count for visual feedback
              setDownloadedIds((prev) => new Set(prev).add(`manual-${Date.now()}`));
            }}
          />
        </div>
      </main>
    </div>
  );
}
