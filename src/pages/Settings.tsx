import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { ArrowLeft, Save, CheckCircle, AlertCircle, ExternalLink, Download } from 'lucide-react';
import { Spinner } from '../components/common/Spinner';
import {
  getSetting,
  configureApiKeys,
  configureR2,
  checkR2Connection,
  getBaseDir,
  seedArtistsFromLastFm,
  configureSpotify,
  configureGoogleApi,
  configureFanartTv,
  configureMuzooka,
  configureDiscogs,
} from '../services/tauri';

export function Settings() {
  const navigate = useNavigate();

  // API Keys
  const [unsplashKey, setUnsplashKey] = useState('');
  const [pexelsKey, setPexelsKey] = useState('');
  const [flickrKey, setFlickrKey] = useState('');

  // Google API
  const [googleApiKey, setGoogleApiKey] = useState('');
  const [googleSearchEngineId, setGoogleSearchEngineId] = useState('');

  // Fanart.tv API
  const [fanartTvApiKey, setFanartTvApiKey] = useState('');

  // Muzooka API
  const [muzookaApiKey, setMuzookaApiKey] = useState('');

  // Discogs API
  const [discogsToken, setDiscogsToken] = useState('');

  // Spotify
  const [spotifyClientId, setSpotifyClientId] = useState('');
  const [spotifyClientSecret, setSpotifyClientSecret] = useState('');

  // R2 Config
  const [r2AccountId, setR2AccountId] = useState('');
  const [r2AccessKeyId, setR2AccessKeyId] = useState('');
  const [r2SecretKey, setR2SecretKey] = useState('');
  const [r2BucketName, setR2BucketName] = useState('');

  // Seeding
  const [lastfmApiKey, setLastfmApiKey] = useState('');
  const [seedCount, setSeedCount] = useState(1000);
  const [isSeeding, setIsSeeding] = useState(false);

  // State
  const [isLoading, setIsLoading] = useState(true);
  const [isSaving, setIsSaving] = useState(false);
  const [saveMessage, setSaveMessage] = useState<{ type: 'success' | 'error'; text: string } | null>(null);
  const [r2Connected, setR2Connected] = useState<boolean | null>(null);
  const [baseDir, setBaseDir] = useState('');

  useEffect(() => {
    const loadSettings = async () => {
      try {
        const [
          unsplash,
          pexels,
          flickr,
          googleKey,
          googleCx,
          fanartTv,
          muzooka,
          discogs,
          spotifyId,
          spotifySecret,
          accountId,
          accessKey,
          secretKey,
          bucket,
          dir,
        ] = await Promise.all([
          getSetting('unsplash_access_key'),
          getSetting('pexels_api_key'),
          getSetting('flickr_api_key'),
          getSetting('google_api_key'),
          getSetting('google_search_engine_id'),
          getSetting('fanart_tv_api_key'),
          getSetting('muzooka_api_key'),
          getSetting('discogs_token'),
          getSetting('spotify_client_id'),
          getSetting('spotify_client_secret'),
          getSetting('r2_account_id'),
          getSetting('r2_access_key_id'),
          getSetting('r2_secret_access_key'),
          getSetting('r2_bucket_name'),
          getBaseDir(),
        ]);

        setUnsplashKey(unsplash || '');
        setPexelsKey(pexels || '');
        setFlickrKey(flickr || '');
        setGoogleApiKey(googleKey || '');
        setGoogleSearchEngineId(googleCx || '');
        setFanartTvApiKey(fanartTv || '');
        setMuzookaApiKey(muzooka || '');
        setDiscogsToken(discogs || '');
        setSpotifyClientId(spotifyId || '');
        setSpotifyClientSecret(spotifySecret || '');
        setR2AccountId(accountId || '');
        setR2AccessKeyId(accessKey || '');
        setR2SecretKey(secretKey || '');
        setR2BucketName(bucket || '');
        setBaseDir(dir);

        // Check R2 connection
        const connected = await checkR2Connection();
        setR2Connected(connected);
      } catch (error) {
        console.error('Failed to load settings:', error);
      } finally {
        setIsLoading(false);
      }
    };

    loadSettings();
  }, []);

  const handleSaveApiKeys = async () => {
    setIsSaving(true);
    setSaveMessage(null);

    try {
      await configureApiKeys(
        unsplashKey || undefined,
        pexelsKey || undefined,
        flickrKey || undefined
      );
      setSaveMessage({ type: 'success', text: 'API keys saved successfully' });
    } catch (error) {
      setSaveMessage({
        type: 'error',
        text: error instanceof Error ? error.message : 'Failed to save API keys',
      });
    } finally {
      setIsSaving(false);
    }
  };

  const handleSaveSpotify = async () => {
    setIsSaving(true);
    setSaveMessage(null);

    try {
      await configureSpotify(spotifyClientId, spotifyClientSecret);
      setSaveMessage({ type: 'success', text: 'Spotify credentials saved successfully' });
    } catch (error) {
      setSaveMessage({
        type: 'error',
        text: error instanceof Error ? error.message : 'Failed to save Spotify credentials',
      });
    } finally {
      setIsSaving(false);
    }
  };

  const handleSaveGoogleApi = async () => {
    setIsSaving(true);
    setSaveMessage(null);

    try {
      await configureGoogleApi(googleApiKey, googleSearchEngineId);
      setSaveMessage({ type: 'success', text: 'Google API configured successfully' });
    } catch (error) {
      setSaveMessage({
        type: 'error',
        text: error instanceof Error ? error.message : 'Failed to configure Google API',
      });
    } finally {
      setIsSaving(false);
    }
  };

  const handleSaveFanartTv = async () => {
    setIsSaving(true);
    setSaveMessage(null);

    try {
      await configureFanartTv(fanartTvApiKey);
      setSaveMessage({ type: 'success', text: 'Fanart.tv API key saved successfully' });
    } catch (error) {
      setSaveMessage({
        type: 'error',
        text: error instanceof Error ? error.message : 'Failed to save Fanart.tv API key',
      });
    } finally {
      setIsSaving(false);
    }
  };

  const handleSaveMuzooka = async () => {
    setIsSaving(true);
    setSaveMessage(null);

    try {
      await configureMuzooka(muzookaApiKey);
      setSaveMessage({ type: 'success', text: 'Muzooka API key saved successfully' });
    } catch (error) {
      setSaveMessage({
        type: 'error',
        text: error instanceof Error ? error.message : 'Failed to save Muzooka API key',
      });
    } finally {
      setIsSaving(false);
    }
  };

  const handleSaveDiscogs = async () => {
    setIsSaving(true);
    setSaveMessage(null);

    try {
      await configureDiscogs(discogsToken);
      setSaveMessage({ type: 'success', text: 'Discogs token saved successfully' });
    } catch (error) {
      setSaveMessage({
        type: 'error',
        text: error instanceof Error ? error.message : 'Failed to save Discogs token',
      });
    } finally {
      setIsSaving(false);
    }
  };

  const handleSaveR2 = async () => {
    setIsSaving(true);
    setSaveMessage(null);

    try {
      await configureR2(r2AccountId, r2AccessKeyId, r2SecretKey, r2BucketName);

      try {
        const connected = await checkR2Connection();
        setR2Connected(connected);
        setSaveMessage({
          type: connected ? 'success' : 'error',
          text: connected ? 'R2 configured successfully' : 'R2 configuration saved but connection test failed. Check your credentials.',
        });
      } catch (connectionError) {
        setR2Connected(false);
        const errorMsg = connectionError instanceof Error ? connectionError.message : String(connectionError);
        setSaveMessage({
          type: 'error',
          text: `R2 connection test failed: ${errorMsg}`,
        });
      }
    } catch (error) {
      setR2Connected(false);
      const errorMsg = error instanceof Error ? error.message : String(error);
      setSaveMessage({
        type: 'error',
        text: `Failed to configure R2: ${errorMsg}`,
      });
    } finally {
      setIsSaving(false);
    }
  };

  const handleSeedArtists = async () => {
    if (!lastfmApiKey) {
      setSaveMessage({ type: 'error', text: 'Last.fm API key is required' });
      return;
    }

    setIsSeeding(true);
    setSaveMessage(null);

    try {
      const added = await seedArtistsFromLastFm(lastfmApiKey, seedCount);
      setSaveMessage({
        type: 'success',
        text: `Successfully added ${added} artists from Last.fm`,
      });
    } catch (error) {
      setSaveMessage({
        type: 'error',
        text: error instanceof Error ? error.message : 'Failed to seed artists',
      });
    } finally {
      setIsSeeding(false);
    }
  };

  if (isLoading) {
    return (
      <div className="min-h-screen bg-gray-100 dark:bg-gray-900 flex items-center justify-center">
        <Spinner size="lg" />
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gray-100 dark:bg-gray-900">
      {/* Header */}
      <header className="bg-white dark:bg-gray-800 border-b border-gray-200 dark:border-gray-700">
        <div className="max-w-3xl mx-auto px-4 py-4 flex items-center gap-4">
          <button
            onClick={() => navigate('/')}
            className="p-2 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors"
          >
            <ArrowLeft className="w-5 h-5 text-gray-600 dark:text-gray-400" />
          </button>
          <h1 className="text-2xl font-bold text-gray-900 dark:text-white">Settings</h1>
        </div>
      </header>

      {/* Main content */}
      <main className="max-w-3xl mx-auto px-4 py-8 space-y-8">
        {/* Save message */}
        {saveMessage && (
          <div
            className={`p-4 rounded-lg flex items-center gap-3 ${
              saveMessage.type === 'success'
                ? 'bg-green-100 dark:bg-green-900/30 text-green-700 dark:text-green-300'
                : 'bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-300'
            }`}
          >
            {saveMessage.type === 'success' ? (
              <CheckCircle className="w-5 h-5" />
            ) : (
              <AlertCircle className="w-5 h-5" />
            )}
            {saveMessage.text}
          </div>
        )}

        {/* Data Directory */}
        <div className="card p-6">
          <h2 className="text-lg font-semibold text-gray-900 dark:text-white mb-4">
            Data Directory
          </h2>
          <p className="text-sm text-gray-600 dark:text-gray-400 mb-2">
            All images and database are stored in:
          </p>
          <code className="block p-3 bg-gray-100 dark:bg-gray-700 rounded-lg text-sm font-mono text-gray-800 dark:text-gray-200">
            {baseDir}
          </code>
        </div>

        {/* API Keys */}
        <div className="card p-6">
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-lg font-semibold text-gray-900 dark:text-white">
              API Keys
            </h2>
            <button
              onClick={handleSaveApiKeys}
              disabled={isSaving}
              className="btn btn-primary flex items-center gap-2"
            >
              {isSaving ? <Spinner size="sm" /> : <Save className="w-4 h-4" />}
              Save
            </button>
          </div>

          <div className="space-y-4">
            <div>
              <div className="flex items-center justify-between mb-1">
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
                  Unsplash Access Key
                </label>
                <a
                  href="https://unsplash.com/developers"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-xs text-primary-600 hover:text-primary-500 flex items-center gap-1"
                >
                  Get key <ExternalLink className="w-3 h-3" />
                </a>
              </div>
              <input
                type="password"
                value={unsplashKey}
                onChange={(e) => setUnsplashKey(e.target.value)}
                placeholder="Enter Unsplash access key"
                className="input"
              />
            </div>

            <div>
              <div className="flex items-center justify-between mb-1">
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
                  Pexels API Key
                </label>
                <a
                  href="https://www.pexels.com/api/"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-xs text-primary-600 hover:text-primary-500 flex items-center gap-1"
                >
                  Get key <ExternalLink className="w-3 h-3" />
                </a>
              </div>
              <input
                type="password"
                value={pexelsKey}
                onChange={(e) => setPexelsKey(e.target.value)}
                placeholder="Enter Pexels API key"
                className="input"
              />
            </div>

            <div>
              <div className="flex items-center justify-between mb-1">
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
                  Flickr API Key
                </label>
                <a
                  href="https://www.flickr.com/services/api/"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-xs text-primary-600 hover:text-primary-500 flex items-center gap-1"
                >
                  Get key <ExternalLink className="w-3 h-3" />
                </a>
              </div>
              <input
                type="password"
                value={flickrKey}
                onChange={(e) => setFlickrKey(e.target.value)}
                placeholder="Enter Flickr API key"
                className="input"
              />
            </div>
          </div>
        </div>

        {/* Google Custom Search API */}
        <div className="card p-6">
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-lg font-semibold text-gray-900 dark:text-white">
              Google Custom Search API
            </h2>
            <button
              onClick={handleSaveGoogleApi}
              disabled={isSaving || !googleApiKey || !googleSearchEngineId}
              className="btn btn-primary flex items-center gap-2"
            >
              {isSaving ? <Spinner size="sm" /> : <Save className="w-4 h-4" />}
              Save & Test
            </button>
          </div>

          <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
            Search for Creative Commons images across the web. Free tier: 100 queries/day.
          </p>

          <div className="space-y-4">
            <div>
              <div className="flex items-center justify-between mb-1">
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
                  API Key
                </label>
                <a
                  href="https://console.cloud.google.com/apis/credentials"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-xs text-primary-600 hover:text-primary-500 flex items-center gap-1"
                >
                  Get key <ExternalLink className="w-3 h-3" />
                </a>
              </div>
              <input
                type="password"
                value={googleApiKey}
                onChange={(e) => setGoogleApiKey(e.target.value)}
                placeholder="Enter Google API key"
                className="input"
              />
              <p className="text-xs text-gray-500 mt-1">
                Enable "Custom Search API" in Google Cloud Console
              </p>
            </div>

            <div>
              <div className="flex items-center justify-between mb-1">
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
                  Search Engine ID (cx)
                </label>
                <a
                  href="https://cse.google.com/cse/all"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-xs text-primary-600 hover:text-primary-500 flex items-center gap-1"
                >
                  Create engine <ExternalLink className="w-3 h-3" />
                </a>
              </div>
              <input
                type="text"
                value={googleSearchEngineId}
                onChange={(e) => setGoogleSearchEngineId(e.target.value)}
                placeholder="e.g., 017576662512468239146:omuauf_lfve"
                className="input"
              />
              <p className="text-xs text-gray-500 mt-1">
                Create a CSE that searches the entire web, then copy the Search Engine ID
              </p>
            </div>
          </div>
        </div>

        {/* Fanart.tv API */}
        <div className="card p-6">
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-lg font-semibold text-gray-900 dark:text-white">
              Fanart.tv API
            </h2>
            <button
              onClick={handleSaveFanartTv}
              disabled={isSaving || !fanartTvApiKey}
              className="btn btn-primary flex items-center gap-2"
            >
              {isSaving ? <Spinner size="sm" /> : <Save className="w-4 h-4" />}
              Save
            </button>
          </div>

          <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
            High-quality artist backgrounds, logos, and thumbnails. Free API key required.
          </p>

          <div className="space-y-4">
            <div>
              <div className="flex items-center justify-between mb-1">
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
                  API Key
                </label>
                <a
                  href="https://fanart.tv/get-an-api-key/"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-xs text-primary-600 hover:text-primary-500 flex items-center gap-1"
                >
                  Get free key <ExternalLink className="w-3 h-3" />
                </a>
              </div>
              <input
                type="password"
                value={fanartTvApiKey}
                onChange={(e) => setFanartTvApiKey(e.target.value)}
                placeholder="Enter Fanart.tv API key"
                className="input"
              />
              <p className="text-xs text-gray-500 mt-1">
                Provides artist backgrounds (1920x1080), thumbnails (1000x1000), and HD logos
              </p>
            </div>
          </div>
        </div>

        {/* TheAudioDB Info */}
        <div className="card p-6">
          <h2 className="text-lg font-semibold text-gray-900 dark:text-white mb-4">
            TheAudioDB
          </h2>
          <p className="text-sm text-gray-600 dark:text-gray-400">
            TheAudioDB provides artist fanart, thumbnails, and metadata. No API key required for basic usage.
            The free tier supports up to 1 request per second.
          </p>
          <div className="mt-4 p-3 bg-green-900/20 rounded-lg">
            <span className="text-green-400 text-sm flex items-center gap-2">
              <span className="w-2 h-2 rounded-full bg-green-400"></span>
              Ready to use - no configuration needed
            </span>
          </div>
        </div>

        {/* Muzooka API */}
        <div className="card p-6">
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-lg font-semibold text-gray-900 dark:text-white">
              Muzooka API
            </h2>
            <button
              onClick={handleSaveMuzooka}
              disabled={isSaving || !muzookaApiKey}
              className="btn btn-primary flex items-center gap-2"
            >
              {isSaving ? <Spinner size="sm" /> : <Save className="w-4 h-4" />}
              Save
            </button>
          </div>

          <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
            Professional artist photos with 3.7M+ high-resolution images. Multiple sizes up to 4K (3840px).
          </p>

          <div className="space-y-4">
            <div>
              <div className="flex items-center justify-between mb-1">
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
                  API Key
                </label>
                <a
                  href="https://developer.muzooka.com/"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-xs text-primary-600 hover:text-primary-500 flex items-center gap-1"
                >
                  Get API key <ExternalLink className="w-3 h-3" />
                </a>
              </div>
              <input
                type="password"
                value={muzookaApiKey}
                onChange={(e) => setMuzookaApiKey(e.target.value)}
                placeholder="Enter Muzooka API key"
                className="input"
              />
              <p className="text-xs text-gray-500 mt-1">
                High priority source - provides face-centered, professionally curated artist photos
              </p>
            </div>
          </div>
        </div>

        {/* Discogs API */}
        <div className="card p-6">
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-lg font-semibold text-gray-900 dark:text-white">
              Discogs API
            </h2>
            <button
              onClick={handleSaveDiscogs}
              disabled={isSaving || !discogsToken}
              className="btn btn-primary flex items-center gap-2"
            >
              {isSaving ? <Spinner size="sm" /> : <Save className="w-4 h-4" />}
              Save
            </button>
          </div>

          <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
            Comprehensive music database with artist images. Rate limited to 60 requests/minute.
          </p>

          <div className="space-y-4">
            <div>
              <div className="flex items-center justify-between mb-1">
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
                  Personal Access Token
                </label>
                <a
                  href="https://www.discogs.com/settings/developers"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-xs text-primary-600 hover:text-primary-500 flex items-center gap-1"
                >
                  Generate token <ExternalLink className="w-3 h-3" />
                </a>
              </div>
              <input
                type="password"
                value={discogsToken}
                onChange={(e) => setDiscogsToken(e.target.value)}
                placeholder="Enter Discogs personal access token"
                className="input"
              />
              <p className="text-xs text-gray-500 mt-1">
                Go to Settings → Developers → Generate new token
              </p>
            </div>
          </div>
        </div>

        {/* Spotify API */}
        <div className="card p-6">
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-lg font-semibold text-gray-900 dark:text-white">
              Spotify API
            </h2>
            <button
              onClick={handleSaveSpotify}
              disabled={isSaving}
              className="btn btn-primary flex items-center gap-2"
            >
              {isSaving ? <Spinner size="sm" /> : <Save className="w-4 h-4" />}
              Save
            </button>
          </div>

          <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
            Required for auto-detecting artist IDs and fetching top artists. Create an app at{' '}
            <a
              href="https://developer.spotify.com/dashboard"
              target="_blank"
              rel="noopener noreferrer"
              className="text-primary-600 hover:text-primary-500"
            >
              Spotify Developer Dashboard
            </a>
            .
          </p>

          <div className="space-y-4">
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Client ID
              </label>
              <input
                type="text"
                value={spotifyClientId}
                onChange={(e) => setSpotifyClientId(e.target.value)}
                placeholder="Your Spotify Client ID"
                className="input"
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Client Secret
              </label>
              <input
                type="password"
                value={spotifyClientSecret}
                onChange={(e) => setSpotifyClientSecret(e.target.value)}
                placeholder="Your Spotify Client Secret"
                className="input"
              />
            </div>
          </div>
        </div>

        {/* Cloudflare R2 */}
        <div className="card p-6">
          <div className="flex items-center justify-between mb-4">
            <div className="flex items-center gap-3">
              <h2 className="text-lg font-semibold text-gray-900 dark:text-white">
                Cloudflare R2
              </h2>
              {r2Connected !== null && (
                <span
                  className={`flex items-center gap-1 text-xs ${
                    r2Connected ? 'text-green-600' : 'text-red-600'
                  }`}
                >
                  <span
                    className={`w-2 h-2 rounded-full ${
                      r2Connected ? 'bg-green-600' : 'bg-red-600'
                    }`}
                  />
                  {r2Connected ? 'Connected' : 'Not connected'}
                </span>
              )}
            </div>
            <button
              onClick={handleSaveR2}
              disabled={isSaving}
              className="btn btn-primary flex items-center gap-2"
            >
              {isSaving ? <Spinner size="sm" /> : <Save className="w-4 h-4" />}
              Save & Test
            </button>
          </div>

          <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
            Configure Cloudflare R2 to sync your curated images to the cloud.
          </p>

          <div className="space-y-4">
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Account ID
              </label>
              <input
                type="text"
                value={r2AccountId}
                onChange={(e) => setR2AccountId(e.target.value)}
                placeholder="Your Cloudflare account ID"
                className="input"
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Access Key ID
              </label>
              <input
                type="password"
                value={r2AccessKeyId}
                onChange={(e) => setR2AccessKeyId(e.target.value)}
                placeholder="R2 access key ID"
                className="input"
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Secret Access Key
              </label>
              <input
                type="password"
                value={r2SecretKey}
                onChange={(e) => setR2SecretKey(e.target.value)}
                placeholder="R2 secret access key"
                className="input"
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Bucket Name
              </label>
              <input
                type="text"
                value={r2BucketName}
                onChange={(e) => setR2BucketName(e.target.value)}
                placeholder="music-artist-images"
                className="input"
              />
            </div>
          </div>
        </div>

        {/* Artist Seeding */}
        <div className="card p-6">
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-lg font-semibold text-gray-900 dark:text-white">
              Seed Artists
            </h2>
            <button
              onClick={handleSeedArtists}
              disabled={isSeeding || !lastfmApiKey}
              className="btn btn-primary flex items-center gap-2"
            >
              {isSeeding ? <Spinner size="sm" /> : <Download className="w-4 h-4" />}
              Seed Artists
            </button>
          </div>

          <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
            Import popular artists from Last.fm to get started quickly.
          </p>

          <div className="space-y-4">
            <div>
              <div className="flex items-center justify-between mb-1">
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
                  Last.fm API Key
                </label>
                <a
                  href="https://www.last.fm/api/account/create"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-xs text-primary-600 hover:text-primary-500 flex items-center gap-1"
                >
                  Get key <ExternalLink className="w-3 h-3" />
                </a>
              </div>
              <input
                type="password"
                value={lastfmApiKey}
                onChange={(e) => setLastfmApiKey(e.target.value)}
                placeholder="Enter Last.fm API key"
                className="input"
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Number of Artists
              </label>
              <select
                value={seedCount}
                onChange={(e) => setSeedCount(Number(e.target.value))}
                className="input"
              >
                <option value={100}>100 artists</option>
                <option value={500}>500 artists</option>
                <option value={1000}>1,000 artists</option>
                <option value={2000}>2,000 artists</option>
                <option value={3000}>3,000 artists</option>
              </select>
            </div>
          </div>
        </div>
      </main>
    </div>
  );
}
