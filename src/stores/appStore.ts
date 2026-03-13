import { create } from 'zustand';
import type { Artist, Image, DashboardStats, SearchResult, RateLimitStatus } from '../types';

interface AppState {
  // Current artist being curated
  currentArtist: Artist | null;
  setCurrentArtist: (artist: Artist | null) => void;

  // Dashboard stats
  dashboardStats: DashboardStats | null;
  setDashboardStats: (stats: DashboardStats) => void;

  // Artists list
  artists: Artist[];
  setArtists: (artists: Artist[]) => void;
  addArtist: (artist: Artist) => void;
  updateArtist: (artist: Artist) => void;

  // Images for current artist
  candidateImages: Image[];
  setCandidateImages: (images: Image[]) => void;
  removeCandidate: (id: number) => void;

  approvedImages: Image[];
  setApprovedImages: (images: Image[]) => void;
  addApprovedImage: (image: Image) => void;

  // Curation state
  currentImageIndex: number;
  setCurrentImageIndex: (index: number) => void;
  nextImage: () => void;
  previousImage: () => void;

  // Search results
  searchResults: Record<string, SearchResult[]>;
  setSearchResults: (results: Record<string, SearchResult[]>) => void;
  clearSearchResults: () => void;

  // Rate limits
  rateLimits: RateLimitStatus;
  setRateLimits: (limits: RateLimitStatus) => void;

  // UI state
  isLoading: boolean;
  setIsLoading: (loading: boolean) => void;

  isSyncing: boolean;
  setIsSyncing: (syncing: boolean) => void;

  // Theme
  isDarkMode: boolean;
  toggleDarkMode: () => void;

  // Filters
  artistFilter: string;
  setArtistFilter: (filter: string) => void;

  artistSearchQuery: string;
  setArtistSearchQuery: (query: string) => void;
}

export const useAppStore = create<AppState>((set, get) => ({
  // Current artist
  currentArtist: null,
  setCurrentArtist: (artist) => set({ currentArtist: artist }),

  // Dashboard stats
  dashboardStats: null,
  setDashboardStats: (stats) => set({ dashboardStats: stats }),

  // Artists
  artists: [],
  setArtists: (artists) => set({ artists }),
  addArtist: (artist) => set((state) => ({ artists: [...state.artists, artist] })),
  updateArtist: (artist) =>
    set((state) => ({
      artists: state.artists.map((a) => (a.id === artist.id ? artist : a)),
    })),

  // Images
  candidateImages: [],
  setCandidateImages: (images) => set({ candidateImages: images, currentImageIndex: 0 }),
  removeCandidate: (id) =>
    set((state) => ({
      candidateImages: state.candidateImages.filter((img) => img.id !== id),
    })),

  approvedImages: [],
  setApprovedImages: (images) => set({ approvedImages: images }),
  addApprovedImage: (image) =>
    set((state) => ({ approvedImages: [...state.approvedImages, image] })),

  // Curation navigation
  currentImageIndex: 0,
  setCurrentImageIndex: (index) => set({ currentImageIndex: index }),
  nextImage: () => {
    const { currentImageIndex, candidateImages } = get();
    if (currentImageIndex < candidateImages.length - 1) {
      set({ currentImageIndex: currentImageIndex + 1 });
    }
  },
  previousImage: () => {
    const { currentImageIndex } = get();
    if (currentImageIndex > 0) {
      set({ currentImageIndex: currentImageIndex - 1 });
    }
  },

  // Search
  searchResults: {},
  setSearchResults: (results) => set({ searchResults: results }),
  clearSearchResults: () => set({ searchResults: {} }),

  // Rate limits
  rateLimits: {},
  setRateLimits: (limits) => set({ rateLimits: limits }),

  // Loading
  isLoading: false,
  setIsLoading: (loading) => set({ isLoading: loading }),

  isSyncing: false,
  setIsSyncing: (syncing) => set({ isSyncing: syncing }),

  // Theme
  isDarkMode: true,
  toggleDarkMode: () =>
    set((state) => {
      const newMode = !state.isDarkMode;
      if (newMode) {
        document.documentElement.classList.add('dark');
      } else {
        document.documentElement.classList.remove('dark');
      }
      return { isDarkMode: newMode };
    }),

  // Filters
  artistFilter: '',
  setArtistFilter: (filter) => set({ artistFilter: filter }),

  artistSearchQuery: '',
  setArtistSearchQuery: (query) => set({ artistSearchQuery: query }),
}));
