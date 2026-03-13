import { useEffect } from 'react';
import { BrowserRouter, Routes, Route } from 'react-router-dom';
import { Dashboard } from './pages/Dashboard';
import { ArtistDetail } from './pages/ArtistDetail';
import { Curation } from './pages/Curation';
import { Search } from './pages/Search';
import { Settings } from './pages/Settings';
import { useAppStore } from './stores/appStore';
import { initDirectories } from './services/tauri';

function App() {
  const { isDarkMode } = useAppStore();

  useEffect(() => {
    // Initialize dark mode
    if (isDarkMode) {
      document.documentElement.classList.add('dark');
    }

    // Initialize directories
    initDirectories().catch(console.error);
  }, [isDarkMode]);

  return (
    <BrowserRouter>
      <Routes>
        <Route path="/" element={<Dashboard />} />
        <Route path="/artist/:slug" element={<ArtistDetail />} />
        <Route path="/artist/:slug/curate" element={<Curation />} />
        <Route path="/artist/:slug/search" element={<Search />} />
        <Route path="/settings" element={<Settings />} />
      </Routes>
    </BrowserRouter>
  );
}

export default App;
