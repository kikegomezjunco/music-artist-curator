import { useEffect, useState, useCallback } from 'react';
import { useNavigate } from 'react-router-dom';
import { Settings, RefreshCw, TrendingUp } from 'lucide-react';
import { StatsCards } from '../components/dashboard/StatsCards';
import { ArtistList } from '../components/dashboard/ArtistList';
import { AddArtistModal } from '../components/dashboard/AddArtistModal';
import { TopArtistsModal } from '../components/dashboard/TopArtistsModal';
import { Spinner } from '../components/common/Spinner';
import { useAppStore } from '../stores/appStore';
import {
  getDashboardStats,
  listArtists,
  searchArtists,
  createArtist,
  getArtist,
} from '../services/tauri';
import type { Artist } from '../types';

export function Dashboard() {
  const navigate = useNavigate();
  const {
    dashboardStats,
    setDashboardStats,
    artists,
    setArtists,
    artistFilter,
    setArtistFilter,
    artistSearchQuery,
    setArtistSearchQuery,
    setCurrentArtist,
  } = useAppStore();

  const [isLoading, setIsLoading] = useState(true);
  const [isAddModalOpen, setIsAddModalOpen] = useState(false);
  const [isTopArtistsModalOpen, setIsTopArtistsModalOpen] = useState(false);

  const loadData = useCallback(async () => {
    setIsLoading(true);
    try {
      const [stats, artistList] = await Promise.all([
        getDashboardStats(),
        artistSearchQuery
          ? searchArtists(artistSearchQuery)
          : listArtists(artistFilter || undefined, 100, 0),
      ]);
      setDashboardStats(stats);
      setArtists(artistList);
    } catch (error) {
      console.error('Failed to load dashboard data:', error);
    } finally {
      setIsLoading(false);
    }
  }, [artistFilter, artistSearchQuery, setDashboardStats, setArtists]);

  useEffect(() => {
    loadData();
  }, [loadData]);

  const handleSelectArtist = async (artist: Artist) => {
    setCurrentArtist(artist);
    navigate(`/artist/${artist.slug}`);
  };

  const handleAddArtist = async (name: string, spotifyId?: string, musicbrainzId?: string) => {
    const id = await createArtist(name, spotifyId, musicbrainzId);
    const newArtist = await getArtist(id);
    if (newArtist) {
      setArtists([newArtist, ...artists]);
      // Refresh stats
      const stats = await getDashboardStats();
      setDashboardStats(stats);
    }
  };

  const handleSearchChange = useCallback(
    (query: string) => {
      setArtistSearchQuery(query);
    },
    [setArtistSearchQuery]
  );

  const handleStatusFilterChange = useCallback(
    (status: string) => {
      setArtistFilter(status);
    },
    [setArtistFilter]
  );

  return (
    <div className="min-h-screen bg-gray-100 dark:bg-gray-900">
      {/* Header */}
      <header className="bg-white dark:bg-gray-800 border-b border-gray-200 dark:border-gray-700">
        <div className="max-w-7xl mx-auto px-4 py-4 flex items-center justify-between">
          <h1 className="text-2xl font-bold text-gray-900 dark:text-white">
            Music Artist Curator
          </h1>
          <div className="flex items-center gap-3">
            <button
              onClick={() => setIsTopArtistsModalOpen(true)}
              className="btn btn-primary flex items-center gap-2"
            >
              <TrendingUp className="w-4 h-4" />
              Top 50 Artists
            </button>
            <button
              onClick={loadData}
              className="btn btn-secondary flex items-center gap-2"
              disabled={isLoading}
            >
              <RefreshCw className={`w-4 h-4 ${isLoading ? 'animate-spin' : ''}`} />
              Refresh
            </button>
            <button
              onClick={() => navigate('/settings')}
              className="btn btn-secondary flex items-center gap-2"
            >
              <Settings className="w-4 h-4" />
              Settings
            </button>
          </div>
        </div>
      </header>

      {/* Main content */}
      <main className="max-w-7xl mx-auto px-4 py-8 space-y-8">
        {/* Stats */}
        {isLoading && !dashboardStats ? (
          <div className="flex justify-center py-8">
            <Spinner size="lg" />
          </div>
        ) : dashboardStats ? (
          <StatsCards stats={dashboardStats} />
        ) : null}

        {/* Artists list */}
        <div>
          <h2 className="text-xl font-semibold text-gray-900 dark:text-white mb-4">
            Artists
          </h2>
          <ArtistList
            artists={artists}
            searchQuery={artistSearchQuery}
            onSearchChange={handleSearchChange}
            statusFilter={artistFilter}
            onStatusFilterChange={handleStatusFilterChange}
            onSelectArtist={handleSelectArtist}
            onAddArtist={() => setIsAddModalOpen(true)}
          />
        </div>
      </main>

      {/* Add artist modal */}
      <AddArtistModal
        isOpen={isAddModalOpen}
        onClose={() => setIsAddModalOpen(false)}
        onAdd={handleAddArtist}
      />

      {/* Top artists modal */}
      <TopArtistsModal
        isOpen={isTopArtistsModalOpen}
        onClose={() => setIsTopArtistsModalOpen(false)}
        onArtistsAdded={loadData}
      />
    </div>
  );
}
