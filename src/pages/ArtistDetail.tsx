import { useEffect, useState, useCallback } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { convertFileSrc } from '@tauri-apps/api/core';
import {
  ArrowLeft,
  Search,
  Upload,
  FolderOpen,
  Play,
} from 'lucide-react';
import { StatusBadge } from '../components/common/StatusBadge';
import { ProgressBar } from '../components/common/ProgressBar';
import { Spinner } from '../components/common/Spinner';
import { useAppStore } from '../stores/appStore';
import {
  getArtistBySlug,
  getArtistStats,
  getCandidateImages,
  getApprovedImages,
  updateArtistStatus,
  syncArtistToR2,
} from '../services/tauri';
import type { ArtistStats } from '../types';

export function ArtistDetail() {
  const { slug } = useParams<{ slug: string }>();
  const navigate = useNavigate();
  const {
    currentArtist,
    setCurrentArtist,
    candidateImages,
    setCandidateImages,
    approvedImages,
    setApprovedImages,
    isSyncing,
    setIsSyncing,
  } = useAppStore();

  const [stats, setStats] = useState<ArtistStats | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [syncMessage, setSyncMessage] = useState('');

  const loadArtistData = useCallback(async () => {
    if (!slug) return;

    setIsLoading(true);
    try {
      const artist = await getArtistBySlug(slug);
      if (!artist) {
        navigate('/');
        return;
      }

      setCurrentArtist(artist);

      const [artistStats, candidates, approved] = await Promise.all([
        getArtistStats(artist.id),
        getCandidateImages(artist.id, 100),
        getApprovedImages(artist.id),
      ]);

      setStats(artistStats);
      setCandidateImages(candidates);
      setApprovedImages(approved);

      // Update status to in_progress if pending and has candidates
      if (artist.status === 'pending' && candidates.length > 0) {
        await updateArtistStatus(artist.id, 'in_progress');
        setCurrentArtist({ ...artist, status: 'in_progress' });
      }
    } catch (error) {
      console.error('Failed to load artist data:', error);
    } finally {
      setIsLoading(false);
    }
  }, [slug, navigate, setCurrentArtist, setCandidateImages, setApprovedImages]);

  useEffect(() => {
    loadArtistData();
  }, [loadArtistData]);

  const handleStartCuration = () => {
    if (currentArtist) {
      navigate(`/artist/${currentArtist.slug}/curate`);
    }
  };

  const handleSearchImages = () => {
    if (currentArtist) {
      navigate(`/artist/${currentArtist.slug}/search`);
    }
  };

  const handleImportImages = () => {
    // Open file dialog for importing images
    // This will be implemented with Tauri's dialog plugin
  };

  const handleSync = async () => {
    if (!currentArtist) return;

    setIsSyncing(true);
    setSyncMessage('');

    try {
      const uploadedCount = await syncArtistToR2(currentArtist.id);
      setSyncMessage(`Successfully uploaded ${uploadedCount} images to R2`);

      // Reload data
      await loadArtistData();
    } catch (error) {
      setSyncMessage(`Sync failed: ${error instanceof Error ? error.message : 'Unknown error'}`);
    } finally {
      setIsSyncing(false);
    }
  };

  if (isLoading) {
    return (
      <div className="min-h-screen bg-gray-100 dark:bg-gray-900 flex items-center justify-center">
        <Spinner size="lg" />
      </div>
    );
  }

  if (!currentArtist) {
    return null;
  }

  const canSync = stats && stats.approved >= 60;

  return (
    <div className="min-h-screen bg-gray-100 dark:bg-gray-900">
      {/* Header */}
      <header className="bg-white dark:bg-gray-800 border-b border-gray-200 dark:border-gray-700">
        <div className="max-w-7xl mx-auto px-4 py-4">
          <div className="flex items-center gap-4">
            <button
              onClick={() => navigate('/')}
              className="p-2 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors"
            >
              <ArrowLeft className="w-5 h-5 text-gray-600 dark:text-gray-400" />
            </button>
            <div className="flex-1">
              <h1 className="text-2xl font-bold text-gray-900 dark:text-white">
                {currentArtist.name}
              </h1>
              <div className="flex items-center gap-3 mt-1">
                <StatusBadge status={currentArtist.status} />
                <span className="text-sm text-gray-500 dark:text-gray-400">
                  Target: {currentArtist.target_images} images
                </span>
              </div>
            </div>
          </div>
        </div>
      </header>

      {/* Main content */}
      <main className="max-w-7xl mx-auto px-4 py-8 space-y-8">
        {/* Progress card */}
        <div className="card p-6">
          <h2 className="text-lg font-semibold text-gray-900 dark:text-white mb-4">
            Curation Progress
          </h2>

          {stats && (
            <div className="space-y-4">
              <ProgressBar
                current={stats.approved}
                total={currentArtist.target_images}
                color={stats.approved >= currentArtist.target_images ? 'success' : 'primary'}
              />

              <div className="grid grid-cols-2 sm:grid-cols-4 gap-4">
                <div className="text-center">
                  <p className="text-2xl font-bold text-gray-900 dark:text-white">
                    {candidateImages.length}
                  </p>
                  <p className="text-sm text-gray-500 dark:text-gray-400">Candidates</p>
                </div>
                <div className="text-center">
                  <p className="text-2xl font-bold text-green-600">{stats.approved}</p>
                  <p className="text-sm text-gray-500 dark:text-gray-400">Approved</p>
                </div>
                <div className="text-center">
                  <p className="text-2xl font-bold text-red-600">{stats.rejected}</p>
                  <p className="text-sm text-gray-500 dark:text-gray-400">Rejected</p>
                </div>
                <div className="text-center">
                  <p className="text-2xl font-bold text-purple-600">{stats.uploaded}</p>
                  <p className="text-sm text-gray-500 dark:text-gray-400">Uploaded</p>
                </div>
              </div>
            </div>
          )}
        </div>

        {/* Actions */}
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
          <button
            onClick={handleStartCuration}
            disabled={candidateImages.length === 0}
            className="card p-6 flex flex-col items-center gap-3 hover:ring-2 hover:ring-primary-500 transition-all disabled:opacity-50 disabled:cursor-not-allowed"
          >
            <div className="p-3 bg-primary-100 dark:bg-primary-900/30 rounded-xl">
              <Play className="w-8 h-8 text-primary-600" />
            </div>
            <div className="text-center">
              <p className="font-medium text-gray-900 dark:text-white">Start Curation</p>
              <p className="text-sm text-gray-500 dark:text-gray-400">
                {candidateImages.length} images to review
              </p>
            </div>
          </button>

          <button
            onClick={handleSearchImages}
            className="card p-6 flex flex-col items-center gap-3 hover:ring-2 hover:ring-primary-500 transition-all"
          >
            <div className="p-3 bg-blue-100 dark:bg-blue-900/30 rounded-xl">
              <Search className="w-8 h-8 text-blue-600" />
            </div>
            <div className="text-center">
              <p className="font-medium text-gray-900 dark:text-white">Search Images</p>
              <p className="text-sm text-gray-500 dark:text-gray-400">
                Find new images from APIs
              </p>
            </div>
          </button>

          <button
            onClick={handleImportImages}
            className="card p-6 flex flex-col items-center gap-3 hover:ring-2 hover:ring-primary-500 transition-all"
          >
            <div className="p-3 bg-yellow-100 dark:bg-yellow-900/30 rounded-xl">
              <FolderOpen className="w-8 h-8 text-yellow-600" />
            </div>
            <div className="text-center">
              <p className="font-medium text-gray-900 dark:text-white">Import Images</p>
              <p className="text-sm text-gray-500 dark:text-gray-400">
                Add images from files
              </p>
            </div>
          </button>

          <button
            onClick={handleSync}
            disabled={!canSync || isSyncing}
            className="card p-6 flex flex-col items-center gap-3 hover:ring-2 hover:ring-primary-500 transition-all disabled:opacity-50 disabled:cursor-not-allowed"
          >
            <div className="p-3 bg-green-100 dark:bg-green-900/30 rounded-xl">
              {isSyncing ? (
                <Spinner size="md" />
              ) : (
                <Upload className="w-8 h-8 text-green-600" />
              )}
            </div>
            <div className="text-center">
              <p className="font-medium text-gray-900 dark:text-white">Sync to R2</p>
              <p className="text-sm text-gray-500 dark:text-gray-400">
                {canSync ? 'Upload approved images' : 'Need 60+ approved'}
              </p>
            </div>
          </button>
        </div>

        {/* Sync message */}
        {syncMessage && (
          <div
            className={`p-4 rounded-lg ${
              syncMessage.includes('failed')
                ? 'bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-300'
                : 'bg-green-100 dark:bg-green-900/30 text-green-700 dark:text-green-300'
            }`}
          >
            {syncMessage}
          </div>
        )}

        {/* Approved images gallery */}
        {approvedImages.length > 0 && (
          <div className="card p-6">
            <h2 className="text-lg font-semibold text-gray-900 dark:text-white mb-4">
              Approved Images ({approvedImages.length})
            </h2>
            <div className="grid grid-cols-4 sm:grid-cols-6 lg:grid-cols-8 gap-2">
              {approvedImages.slice(0, 24).map((image) => (
                <div
                  key={image.id}
                  className="aspect-video bg-gray-200 dark:bg-gray-700 rounded overflow-hidden"
                >
                  {image.thumbnail_path ? (
                    <img
                      src={convertFileSrc(image.thumbnail_path)}
                      alt=""
                      className="w-full h-full object-cover"
                      loading="lazy"
                    />
                  ) : image.local_path ? (
                    <img
                      src={convertFileSrc(image.local_path)}
                      alt=""
                      className="w-full h-full object-cover"
                      loading="lazy"
                    />
                  ) : null}
                </div>
              ))}
              {approvedImages.length > 24 && (
                <div className="aspect-video bg-gray-200 dark:bg-gray-700 rounded flex items-center justify-center text-gray-500">
                  +{approvedImages.length - 24}
                </div>
              )}
            </div>
          </div>
        )}
      </main>
    </div>
  );
}
