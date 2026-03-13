import { useEffect, useState } from 'react';
import { Search, Plus, ChevronRight } from 'lucide-react';
import { StatusBadge } from '../common/StatusBadge';
import { ProgressBar } from '../common/ProgressBar';
import type { Artist, ArtistStats } from '../../types';
import { getArtistStats } from '../../services/tauri';

interface ArtistListProps {
  artists: Artist[];
  searchQuery: string;
  onSearchChange: (query: string) => void;
  statusFilter: string;
  onStatusFilterChange: (status: string) => void;
  onSelectArtist: (artist: Artist) => void;
  onAddArtist: () => void;
}

interface ArtistRowProps {
  artist: Artist;
  onClick: () => void;
}

function ArtistRow({ artist, onClick }: ArtistRowProps) {
  const [stats, setStats] = useState<ArtistStats | null>(null);

  useEffect(() => {
    getArtistStats(artist.id).then(setStats).catch(console.error);
  }, [artist.id]);

  const progress = stats ? stats.approved : 0;

  return (
    <button
      onClick={onClick}
      className="w-full flex items-center gap-4 p-4 hover:bg-gray-50 dark:hover:bg-gray-700 transition-colors text-left border-b border-gray-200 dark:border-gray-700 last:border-b-0"
    >
      {/* Artist info */}
      <div className="flex-1 min-w-0">
        <h3 className="font-medium text-gray-900 dark:text-white truncate">
          {artist.name}
        </h3>
        <p className="text-sm text-gray-500 dark:text-gray-400">
          {stats ? `${stats.approved} / ${artist.target_images} images` : 'Loading...'}
        </p>
      </div>

      {/* Progress */}
      <div className="w-32 hidden sm:block">
        <ProgressBar
          current={progress}
          total={artist.target_images}
          showLabel={false}
          color={progress >= artist.target_images ? 'success' : 'primary'}
        />
      </div>

      {/* Status */}
      <StatusBadge status={artist.status} />

      {/* Arrow */}
      <ChevronRight className="w-5 h-5 text-gray-400" />
    </button>
  );
}

export function ArtistList({
  artists,
  searchQuery,
  onSearchChange,
  statusFilter,
  onStatusFilterChange,
  onSelectArtist,
  onAddArtist,
}: ArtistListProps) {
  const statusOptions = [
    { value: '', label: 'All' },
    { value: 'pending', label: 'Pending' },
    { value: 'in_progress', label: 'In Progress' },
    { value: 'completed', label: 'Completed' },
    { value: 'needs_more', label: 'Needs More' },
  ];

  return (
    <div className="card overflow-hidden">
      {/* Header */}
      <div className="p-4 border-b border-gray-200 dark:border-gray-700">
        <div className="flex flex-col sm:flex-row gap-4">
          {/* Search */}
          <div className="relative flex-1">
            <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-400" />
            <input
              type="text"
              placeholder="Search artists..."
              value={searchQuery}
              onChange={(e) => onSearchChange(e.target.value)}
              className="input pl-10"
            />
          </div>

          {/* Status filter */}
          <select
            value={statusFilter}
            onChange={(e) => onStatusFilterChange(e.target.value)}
            className="input w-auto"
          >
            {statusOptions.map((option) => (
              <option key={option.value} value={option.value}>
                {option.label}
              </option>
            ))}
          </select>

          {/* Add button */}
          <button onClick={onAddArtist} className="btn btn-primary flex items-center gap-2">
            <Plus className="w-5 h-5" />
            <span className="hidden sm:inline">Add Artist</span>
          </button>
        </div>
      </div>

      {/* List */}
      <div className="max-h-[600px] overflow-y-auto">
        {artists.length === 0 ? (
          <div className="p-8 text-center text-gray-500 dark:text-gray-400">
            <p>No artists found</p>
            <button onClick={onAddArtist} className="mt-2 text-primary-600 hover:text-primary-500">
              Add your first artist
            </button>
          </div>
        ) : (
          artists.map((artist) => (
            <ArtistRow
              key={artist.id}
              artist={artist}
              onClick={() => onSelectArtist(artist)}
            />
          ))
        )}
      </div>
    </div>
  );
}
