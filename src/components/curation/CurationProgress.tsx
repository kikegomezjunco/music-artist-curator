import { ProgressBar } from '../common/ProgressBar';
import type { ArtistStats } from '../../types';

interface CurationProgressProps {
  stats: ArtistStats;
  targetImages: number;
  currentIndex: number;
  totalCandidates: number;
}

export function CurationProgress({
  stats,
  targetImages,
  currentIndex,
  totalCandidates,
}: CurationProgressProps) {
  const reviewed = stats.approved + stats.rejected;
  const progressColor =
    stats.approved >= targetImages
      ? 'success'
      : stats.approved >= targetImages * 0.75
      ? 'primary'
      : stats.approved >= targetImages * 0.5
      ? 'warning'
      : 'primary';

  return (
    <div className="bg-gray-800 border-t border-gray-700 px-6 py-4">
      {/* Main progress bar - approved vs target */}
      <div className="mb-4">
        <div className="flex justify-between text-sm text-gray-400 mb-1">
          <span>Approved Images</span>
          <span>{stats.approved} / {targetImages} target</span>
        </div>
        <ProgressBar
          current={stats.approved}
          total={targetImages}
          color={progressColor}
          showLabel={false}
        />
      </div>

      {/* Stats row */}
      <div className="flex items-center justify-between text-sm">
        <div className="flex items-center gap-6">
          <div className="flex items-center gap-2">
            <span className="w-3 h-3 rounded-full bg-green-500"></span>
            <span className="text-gray-300">Approved: {stats.approved}</span>
          </div>
          <div className="flex items-center gap-2">
            <span className="w-3 h-3 rounded-full bg-red-500"></span>
            <span className="text-gray-300">Rejected: {stats.rejected}</span>
          </div>
          <div className="flex items-center gap-2">
            <span className="w-3 h-3 rounded-full bg-gray-500"></span>
            <span className="text-gray-300">Pending: {totalCandidates}</span>
          </div>
        </div>

        <div className="text-gray-400">
          Reviewing: {currentIndex + 1} / {totalCandidates + reviewed}
        </div>
      </div>
    </div>
  );
}
