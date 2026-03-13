import { Users, Clock, CheckCircle, AlertCircle, Image as ImageIcon } from 'lucide-react';
import type { DashboardStats } from '../../types';

interface StatsCardsProps {
  stats: DashboardStats;
}

interface StatCardProps {
  title: string;
  value: number;
  icon: React.ReactNode;
  color: string;
  onClick?: () => void;
}

function StatCard({ title, value, icon, color, onClick }: StatCardProps) {
  return (
    <button
      onClick={onClick}
      className={`card p-6 flex items-center gap-4 hover:ring-2 hover:ring-primary-500 transition-all ${
        onClick ? 'cursor-pointer' : 'cursor-default'
      }`}
    >
      <div className={`p-3 rounded-xl ${color}`}>{icon}</div>
      <div className="text-left">
        <p className="text-sm text-gray-500 dark:text-gray-400">{title}</p>
        <p className="text-2xl font-bold text-gray-900 dark:text-white">{value.toLocaleString()}</p>
      </div>
    </button>
  );
}

export function StatsCards({ stats }: StatsCardsProps) {
  return (
    <div className="grid grid-cols-2 lg:grid-cols-5 gap-4">
      <StatCard
        title="Total Artists"
        value={stats.total_artists}
        icon={<Users className="w-6 h-6 text-primary-600" />}
        color="bg-primary-100 dark:bg-primary-900/30"
      />
      <StatCard
        title="Pending"
        value={stats.pending}
        icon={<Clock className="w-6 h-6 text-gray-600" />}
        color="bg-gray-100 dark:bg-gray-700"
      />
      <StatCard
        title="In Progress"
        value={stats.in_progress}
        icon={<ImageIcon className="w-6 h-6 text-blue-600" />}
        color="bg-blue-100 dark:bg-blue-900/30"
      />
      <StatCard
        title="Completed"
        value={stats.completed}
        icon={<CheckCircle className="w-6 h-6 text-green-600" />}
        color="bg-green-100 dark:bg-green-900/30"
      />
      <StatCard
        title="Needs More"
        value={stats.needs_more}
        icon={<AlertCircle className="w-6 h-6 text-yellow-600" />}
        color="bg-yellow-100 dark:bg-yellow-900/30"
      />
    </div>
  );
}
