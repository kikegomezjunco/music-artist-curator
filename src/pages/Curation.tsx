import { useEffect, useState, useCallback } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { ArrowLeft } from 'lucide-react';
import { ImageViewer } from '../components/curation/ImageViewer';
import { MetadataPanel } from '../components/curation/MetadataPanel';
import { CurationProgress } from '../components/curation/CurationProgress';
import { Spinner } from '../components/common/Spinner';
import { useCurationKeyboard } from '../hooks/useKeyboard';
import { useAppStore } from '../stores/appStore';
import {
  getArtistBySlug,
  getArtistStats,
  getCandidateImages,
  approveImage,
  rejectImage,
  updateArtistStatus,
} from '../services/tauri';
import type { ArtistStats } from '../types';

export function Curation() {
  const { slug } = useParams<{ slug: string }>();
  const navigate = useNavigate();
  const {
    currentArtist,
    setCurrentArtist,
    candidateImages,
    setCandidateImages,
    currentImageIndex,
    setCurrentImageIndex,
    removeCandidate,
  } = useAppStore();

  const [stats, setStats] = useState<ArtistStats | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [isProcessing, setIsProcessing] = useState(false);
  const [animation, setAnimation] = useState<'left' | 'right' | null>(null);

  const loadData = useCallback(async () => {
    if (!slug) return;

    setIsLoading(true);
    try {
      const artist = await getArtistBySlug(slug);
      if (!artist) {
        navigate('/');
        return;
      }

      setCurrentArtist(artist);

      const [artistStats, candidates] = await Promise.all([
        getArtistStats(artist.id),
        getCandidateImages(artist.id, 100),
      ]);

      setStats(artistStats);
      setCandidateImages(candidates);
      setCurrentImageIndex(0);
    } catch (error) {
      console.error('Failed to load curation data:', error);
    } finally {
      setIsLoading(false);
    }
  }, [slug, navigate, setCurrentArtist, setCandidateImages, setCurrentImageIndex]);

  useEffect(() => {
    loadData();
  }, [loadData]);

  const currentImage = candidateImages[currentImageIndex];

  const handleApprove = useCallback(async () => {
    if (!currentImage || !currentArtist || isProcessing) return;

    setIsProcessing(true);
    setAnimation('right');

    try {
      await approveImage(currentImage.id, currentArtist.slug);

      // Update stats
      setStats((prev) =>
        prev
          ? { ...prev, approved: prev.approved + 1, total_candidates: prev.total_candidates - 1 }
          : prev
      );

      // Remove from candidates
      removeCandidate(currentImage.id);

      // Check if we've hit the target
      if (stats && stats.approved + 1 >= currentArtist.target_images) {
        await updateArtistStatus(currentArtist.id, 'completed');
      }
    } catch (error) {
      console.error('Failed to approve image:', error);
    } finally {
      setIsProcessing(false);
      setTimeout(() => setAnimation(null), 300);
    }
  }, [currentImage, currentArtist, isProcessing, stats, removeCandidate]);

  const handleReject = useCallback(async () => {
    if (!currentImage || isProcessing) return;

    setIsProcessing(true);
    setAnimation('left');

    try {
      await rejectImage(currentImage.id);

      // Update stats
      setStats((prev) =>
        prev
          ? { ...prev, rejected: prev.rejected + 1, total_candidates: prev.total_candidates - 1 }
          : prev
      );

      // Remove from candidates
      removeCandidate(currentImage.id);
    } catch (error) {
      console.error('Failed to reject image:', error);
    } finally {
      setIsProcessing(false);
      setTimeout(() => setAnimation(null), 300);
    }
  }, [currentImage, isProcessing, removeCandidate]);

  const handleZoom = useCallback(() => {
    // Zoom is handled by the ImageViewer component
  }, []);

  const handleBack = useCallback(() => {
    navigate(`/artist/${slug}`);
  }, [navigate, slug]);

  // Keyboard shortcuts
  useCurationKeyboard(handleApprove, handleReject, handleZoom, handleBack, !isProcessing);

  if (isLoading) {
    return (
      <div className="min-h-screen bg-gray-900 flex items-center justify-center">
        <Spinner size="lg" />
      </div>
    );
  }

  if (!currentArtist || !stats) {
    return null;
  }

  // No more candidates
  if (candidateImages.length === 0) {
    return (
      <div className="min-h-screen bg-gray-900 flex flex-col items-center justify-center text-white">
        <h2 className="text-2xl font-bold mb-4">All Images Reviewed!</h2>
        <p className="text-gray-400 mb-2">
          {stats.approved >= currentArtist.target_images
            ? `You've approved ${stats.approved} images. This artist is ready for sync!`
            : `You've approved ${stats.approved} images. Need ${currentArtist.target_images - stats.approved} more.`}
        </p>
        <div className="flex gap-4 mt-6">
          <button onClick={handleBack} className="btn btn-secondary">
            Back to Artist
          </button>
          <button
            onClick={() => navigate(`/artist/${slug}/search`)}
            className="btn btn-primary"
          >
            Search for More Images
          </button>
        </div>
      </div>
    );
  }

  return (
    <div className="h-screen bg-gray-900 flex flex-col">
      {/* Header */}
      <header className="bg-gray-800 border-b border-gray-700 px-4 py-3 flex items-center justify-between">
        <div className="flex items-center gap-4">
          <button
            onClick={handleBack}
            className="p-2 hover:bg-gray-700 rounded-lg transition-colors"
          >
            <ArrowLeft className="w-5 h-5 text-gray-400" />
          </button>
          <h1 className="text-xl font-bold text-white">{currentArtist.name}</h1>
        </div>
        <div className="flex items-center gap-4">
          <span className="text-gray-400 text-sm">
            Use ← → arrow keys or click buttons
          </span>
        </div>
      </header>

      {/* Image viewer */}
      {currentImage && (
        <ImageViewer
          image={currentImage}
          isAnimating={animation}
        />
      )}

      {/* Metadata panel */}
      {currentImage && <MetadataPanel image={currentImage} />}

      {/* Progress */}
      <CurationProgress
        stats={stats}
        targetImages={currentArtist.target_images}
        currentIndex={currentImageIndex}
        totalCandidates={candidateImages.length}
      />

      {/* Action buttons */}
      <div className="bg-gray-800 border-t border-gray-700 px-6 py-4 flex justify-center gap-8">
        <button
          onClick={handleReject}
          disabled={isProcessing}
          className="btn btn-danger px-8 py-3 text-lg flex items-center gap-2"
        >
          <span>←</span> Reject
        </button>
        <button
          onClick={handleApprove}
          disabled={isProcessing}
          className="btn btn-success px-8 py-3 text-lg flex items-center gap-2"
        >
          Approve <span>→</span>
        </button>
      </div>
    </div>
  );
}
