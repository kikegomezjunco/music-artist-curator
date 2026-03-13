import { clsx } from 'clsx';

interface StatusBadgeProps {
  status: string;
  className?: string;
}

const statusStyles: Record<string, string> = {
  pending: 'badge-pending',
  in_progress: 'badge-in-progress',
  completed: 'badge-completed',
  needs_more: 'badge-needs-more',
  candidate: 'badge-pending',
  approved: 'badge-completed',
  rejected: 'bg-red-100 text-red-800 dark:bg-red-900 dark:text-red-300',
  uploaded: 'bg-purple-100 text-purple-800 dark:bg-purple-900 dark:text-purple-300',
};

const statusLabels: Record<string, string> = {
  pending: 'Pending',
  in_progress: 'In Progress',
  completed: 'Completed',
  needs_more: 'Needs More',
  candidate: 'Candidate',
  approved: 'Approved',
  rejected: 'Rejected',
  uploaded: 'Uploaded',
};

export function StatusBadge({ status, className }: StatusBadgeProps) {
  return (
    <span className={clsx('badge', statusStyles[status] || 'badge-pending', className)}>
      {statusLabels[status] || status}
    </span>
  );
}
