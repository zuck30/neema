(function () {
  const root = document.documentElement;

  function setTheme(dark) {
    root.setAttribute('data-theme', dark ? 'dark' : 'light');
    const sun = document.querySelector('.sun-icon');
    const moon = document.querySelector('.moon-icon');
    if (sun) sun.style.display = dark ? 'none' : 'block';
    if (moon) moon.style.display = dark ? 'block' : 'none';
  }

  const savedTheme = localStorage.getItem('neema-theme');
  const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
  const initialDark = savedTheme ? savedTheme === 'dark' : prefersDark;
  setTheme(initialDark);

  const themeToggle = document.querySelector('.theme-toggle');
  if (themeToggle) {
    themeToggle.addEventListener('click', function () {
      const isDark = root.getAttribute('data-theme') !== 'light';
      const nextDark = !isDark;
      setTheme(nextDark);
      localStorage.setItem('neema-theme', nextDark ? 'dark' : 'light');
    });
  }

  const navToggle = document.querySelector('.nav-toggle');
  const nav = document.getElementById('main-nav');
  if (navToggle && nav) {
    function setOpen(open) {
      nav.classList.toggle('open', open);
      navToggle.setAttribute('aria-expanded', open ? 'true' : 'false');
    }

    navToggle.addEventListener('click', function () {
      setOpen(!nav.classList.contains('open'));
    });

    nav.addEventListener('click', function (event) {
      if (event.target.closest('a')) setOpen(false);
    });

    document.addEventListener('click', function (event) {
      if (!nav.classList.contains('open')) return;
      if (!nav.contains(event.target) && !navToggle.contains(event.target)) setOpen(false);
    });

    document.addEventListener('keydown', function (event) {
      if (event.key === 'Escape') setOpen(false);
    });
  }

  const releasesApi = 'https://api.github.com/repos/zuck30/neema/releases?per_page=100';
  const releaseUrl = 'https://github.com/zuck30/neema/releases/latest';

  function setDownloadLinks(release) {
    if (!release || !Array.isArray(release.assets)) return;
    const assets = release.assets;
    const dmg =
      assets.find(function (asset) {
        return /universal.*\.dmg$/i.test(asset.name);
      }) ||
      assets.find(function (asset) {
        return /\.dmg$/i.test(asset.name);
      }) ||
      null;
    const appTar =
      assets.find(function (asset) {
        return /universal.*\.app\.tar\.gz$/i.test(asset.name);
      }) ||
      assets.find(function (asset) {
        return /\.app\.tar\.gz$/i.test(asset.name);
      }) ||
      null;

    document.querySelectorAll('[data-download="dmg"]').forEach(function (link) {
      if (dmg) {
        link.href = dmg.browser_download_url;
        link.removeAttribute('target');
        link.removeAttribute('rel');
      } else {
        link.href = release.html_url || releaseUrl;
      }
    });

    document.querySelectorAll('[data-download="app"]').forEach(function (link) {
      if (appTar) {
        link.href = appTar.browser_download_url;
        link.removeAttribute('target');
        link.removeAttribute('rel');
      } else {
        link.href = release.html_url || releaseUrl;
      }
    });

    document.querySelectorAll('[data-release-link]').forEach(function (link) {
      link.href = release.html_url || releaseUrl;
    });
  }

  function setReleaseMeta(release) {
    if (!release) return;
    const version = release.tag_name || release.name || 'Latest release';
    document.querySelectorAll('[data-release-version]').forEach(function (node) {
      node.textContent = version;
    });
    const date = release.published_at ? new Date(release.published_at) : null;
    if (date && !Number.isNaN(date.getTime())) {
      const formatted = date.toLocaleDateString(undefined, {
        year: 'numeric',
        month: 'short',
        day: 'numeric',
      });
      document.querySelectorAll('[data-release-date]').forEach(function (node) {
        node.textContent = '· ' + formatted;
      });
    }
  }

  function setDownloadCount(releases) {
    const total = (releases || []).reduce(function (sum, release) {
      if (release.draft || !Array.isArray(release.assets)) return sum;
      return (
        sum +
        release.assets.reduce(function (assetSum, asset) {
          return assetSum + (Number(asset.download_count) || 0);
        }, 0)
      );
    }, 0);
    const label = total.toLocaleString() + (total === 1 ? ' download' : ' downloads');
    document.querySelectorAll('[data-download-count]').forEach(function (node) {
      node.textContent = label;
    });
  }

  fetch(releasesApi, { headers: { Accept: 'application/vnd.github+json' } })
    .then(function (response) {
      if (!response.ok) throw new Error('release fetch failed');
      return response.json();
    })
    .then(function (releases) {
      const published = Array.isArray(releases)
        ? releases.filter(function (release) {
            return !release.draft;
          })
        : [];
      const latest = published[0];
      if (!latest) throw new Error('no releases found');
      setDownloadLinks(latest);
      setReleaseMeta(latest);
      setDownloadCount(releases);
    })
    .catch(function () {
      document.querySelectorAll('[data-release-version]').forEach(function (node) {
        node.textContent = 'View latest release';
      });
      document.querySelectorAll('[data-download-count]').forEach(function (node) {
        node.textContent = 'Downloads unavailable';
      });
    });
})();
