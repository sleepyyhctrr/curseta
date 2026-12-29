/* Punterola static site script.
   Zero trackers, zero external requests. Works offline and via file:// or http://. */

(function () {
  'use strict';

  /* ------------------------------------------------------------------------
     Single place to activate downloads when the owner decides to publish.
     Set published: true and fill exact URLs.
     ------------------------------------------------------------------------ */
  const RELEASES = {
    published: false,
    version: '0.1.0',
    urls: {
      'win-installer': '',
      'win-portable': '',
      'linux-appimage': '',
      'linux-deb': '',
      'linux-rpm': '',
      'linux-tar': '',
    },
  };

  /* ------------------------------------------------------------------------
     The screenshots, one of each for every language of the site.
     Paths are relative to the site root (assets/screenshots/).
     ------------------------------------------------------------------------ */
  const lang = document.documentElement.lang === 'es' ? 'es' : 'en';
  const SCREENSHOTS = {
    dark: `assets/screenshots/app-dark-${lang}.webp`,
    light: `assets/screenshots/app-light-${lang}.webp`,
    tryon: `assets/screenshots/app-tryon-dark-${lang}.webp`,
  };
  const rootPrefix = document.currentScript?.dataset?.root || './';
  const data = window.PUNTEROLA_PACKS;
  if (!data) return;

  const I18N = {
    es: {
      styles: {
        all: 'Todos',
        minimal: 'Sencillos',
        classic: 'Clásicos',
        colourful: 'De colores',
        pixel: 'Píxel',
        playful: 'Divertidos',
      },
      roles: {
        arrow: 'Flecha',
        hand: 'Mano',
        ibeam: 'Texto',
        wait: 'Espera',
        size: 'Ajustar',
      },
      by: 'por',
      project: 'Proyecto',
      licence: 'Licencia',
      tryOnPage: 'Probar aquí',
      trying: 'Probando',
      defaultHint: 'Pasa el ratón por un pack para probarlo en la página. Pulsa para fijarlo.',
      lockedHint: (name) => `Llevas ${name} en esta web. Pulsa Esc o «Cursor normal» para quitarlo.`,
      previewHint: (name) => `Vista previa de ${name}. Pulsa para fijarlo mientras exploras.`,
      shareAlike: 'Vista recortada a 32×32 bajo la misma licencia.',
      upstream: 'Basado en',
      switchToLight: 'Claro',
      switchToDark: 'Oscuro',
      switchThemeAria: (next) => `Cambiar a tema ${next}`,
      downloadReady: 'Descargar',
      shotAltDark: 'Galería real de Punterola en tema oscuro con las 18 familias de cursores incluidas',
      shotAltLight: 'Galería real de Punterola en tema claro con las 18 familias de cursores incluidas',
      shotAltTryon: 'Punterola mostrando cómo el cursor de la ventana se transforma al pasar la mano por un pack',
      variantLabel: (fam, v) => `Mostrar variante ${v} de ${fam}`,
      familiesShown: (n) => `${n} ${n === 1 ? 'familia' : 'familias'}`,
    },
    en: {
      styles: {
        all: 'All',
        minimal: 'Simple',
        classic: 'Classic',
        colourful: 'Colourful',
        pixel: 'Pixel',
        playful: 'Playful',
      },
      roles: {
        arrow: 'Arrow',
        hand: 'Hand',
        ibeam: 'Text',
        wait: 'Wait',
        size: 'Resize',
      },
      by: 'by',
      project: 'Project',
      licence: 'Licence',
      tryOnPage: 'Try here',
      trying: 'Trying',
      defaultHint: 'Hover a pack to try it on this page. Click to keep it on.',
      lockedHint: (name) => `Wearing ${name} on this site. Press Esc or “Normal pointer” to reset.`,
      previewHint: (name) => `Previewing ${name}. Click to keep it on while you browse.`,
      shareAlike: 'Preview resized to 32×32 under the same licence.',
      upstream: 'Based on',
      switchToLight: 'Light',
      switchToDark: 'Dark',
      switchThemeAria: (next) => `Switch to ${next} theme`,
      downloadReady: 'Download',
      shotAltDark: 'Real Punterola gallery in dark theme showing the 18 included cursor families',
      shotAltLight: 'Real Punterola gallery in light theme showing the 18 included cursor families',
      shotAltTryon: 'Punterola showing the window pointer transforming on hover over a pack',
      variantLabel: (fam, v) => `Show ${v} variant of ${fam}`,
      familiesShown: (n) => `${n} ${n === 1 ? 'family' : 'families'}`,
    },
  }[lang];

  /* Map variant ID -> { familyObj, variantObj } */
  const variantMap = new Map();
  for (const fam of data.families) {
    for (const v of fam.variants) {
      variantMap.set(v.id, { fam, v });
    }
  }

  /* Selected variant per family slug */
  const selectedVariant = new Map();
  for (const fam of data.families) {
    selectedVariant.set(fam.slug, fam.variants[0].id);
  }

  /* Dynamic stylesheet for live CSS cursor across the page */
  const cursorStyleEl = document.createElement('style');
  cursorStyleEl.id = 'live-cursor-style';
  document.head.appendChild(cursorStyleEl);

  /* State */
  let lockedId = null;
  let activeId = data.featuredIds[0];
  let currentFilter = 'all';
  let shotMode = 'gallery'; // 'gallery' | 'tryon'

  /* DOM refs */
  const themeBtn = document.getElementById('theme-toggle');
  const themeLabel = document.getElementById('theme-label');
  const themeIcon = document.getElementById('theme-icon');
  const featuredGrid = document.getElementById('featured-grid');
  const roleStrip = document.getElementById('role-strip');
  const creditText = document.getElementById('credit-text');
  const creditLinks = document.getElementById('credit-links');
  const creditNote = document.getElementById('credit-note');
  const resetBtn = document.getElementById('reset-pointer');
  const tryonHint = document.getElementById('tryon-hint');
  const filterGroove = document.getElementById('style-filters');
  const packsGrid = document.getElementById('packs-grid');
  const packsCount = document.getElementById('packs-count');
  const appShot = document.getElementById('app-shot');
  const shotBtns = document.querySelectorAll('[data-shot-mode]');

  function currentTheme() {
    const attr = document.documentElement.getAttribute('data-theme');
    if (attr === 'light' || attr === 'dark') return attr;
    return window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
  }

  function updateThemeUI() {
    const theme = currentTheme();
    const isDark = theme === 'dark';
    const nextLabel = isDark ? I18N.switchToLight : I18N.switchToDark;
    if (themeLabel) themeLabel.textContent = nextLabel;
    if (themeBtn) {
      themeBtn.setAttribute('aria-label', I18N.switchThemeAria(nextLabel.toLowerCase()));
      themeBtn.setAttribute('aria-pressed', String(!isDark));
    }
    if (themeIcon) {
      themeIcon.innerHTML = isDark
        ? '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/>'
        : '<path d="M21 12.79A9 9 0 1 1 11.21 3a7 7 0 0 0 9.79 9.79z"/>';
    }
    updateScreenshot();
  }

  function updateScreenshot() {
    if (!appShot) return;
    const theme = currentTheme();
    if (shotMode === 'tryon') {
      appShot.src = rootPrefix + SCREENSHOTS.tryon;
      appShot.alt = I18N.shotAltTryon;
    } else if (theme === 'light') {
      appShot.src = rootPrefix + SCREENSHOTS.light;
      appShot.alt = I18N.shotAltLight;
    } else {
      appShot.src = rootPrefix + SCREENSHOTS.dark;
      appShot.alt = I18N.shotAltDark;
    }
    shotBtns.forEach((btn) => {
      btn.setAttribute('aria-pressed', String(btn.dataset.shotMode === shotMode));
    });
  }

  if (themeBtn) {
    themeBtn.addEventListener('click', () => {
      const next = currentTheme() === 'dark' ? 'light' : 'dark';
      document.documentElement.setAttribute('data-theme', next);
      try {
        localStorage.setItem('punterola-theme', next);
      } catch (_) {}
      updateThemeUI();
    });
  }

  window.matchMedia('(prefers-color-scheme: light)').addEventListener('change', () => {
    if (!document.documentElement.getAttribute('data-theme')) {
      updateThemeUI();
    }
  });

  shotBtns.forEach((btn) => {
    btn.addEventListener('click', () => {
      shotMode = btn.dataset.shotMode || 'gallery';
      updateScreenshot();
    });
  });

  /* Helper: cursor URL string */
  function cursorCss(id, role) {
    const info = variantMap.get(id);
    if (!info) return data.fallbacks[role] || 'auto';
    const [hx, hy] = info.v.hot[role] || [0, 0];
    const fb = data.fallbacks[role] || 'auto';
    return `url("${rootPrefix}assets/cursors/${id}-${role}.png") ${hx} ${hy}, ${fb}`;
  }

  function applyCursorToPage(id) {
    if (!id || !variantMap.has(id)) {
      cursorStyleEl.textContent = '';
      if (resetBtn) resetBtn.hidden = true;
      return;
    }
    const arrow = cursorCss(id, 'arrow');
    const hand = cursorCss(id, 'hand');
    const ibeam = cursorCss(id, 'ibeam');
    const wait = cursorCss(id, 'wait');
    const size = cursorCss(id, 'size');
    cursorStyleEl.textContent = `
      html, body, .tryon-panel { cursor: ${arrow}; }
      a, button, summary, [role="button"], .feat-card, .swatch, [data-role="hand"] { cursor: ${hand}; }
      p, h1, h2, h3, li, td, .zone-text, [data-role="ibeam"] { cursor: ${ibeam}; }
      .zone-text a { cursor: ${hand}; }
      .zone-wait, [data-role="wait"] { cursor: ${wait}; }
      .zone-size, [data-role="size"] { cursor: ${size}; }
      .dl-btn[aria-disabled="true"] { cursor: not-allowed; }
    `;
    if (resetBtn) resetBtn.hidden = false;
  }

  function displayName(fam, v) {
    return v.variant === fam.family ? fam.family : `${fam.family} ${v.variant}`;
  }

  function renderRoleStrip(id) {
    if (!roleStrip) return;
    const info = variantMap.get(id);
    if (!info) return;
    const pixelClass = info.fam.style === 'pixel' ? ' class="is-pixel"' : '';
    roleStrip.innerHTML = data.roles
      .map((role) => {
        const label = I18N.roles[role];
        return `<div class="role-preview" data-role="${role}">
          <span class="role-icon"><img src="${rootPrefix}assets/cursors/${id}-${role}.png" width="32" height="32" alt=""${pixelClass}></span>
          <span class="role-label">${label}</span>
        </div>`;
      })
      .join('');
  }

  function renderCredit(id, isLocked, isLive) {
    const info = variantMap.get(id);
    if (!info) return;
    const { fam, v } = info;
    const name = displayName(fam, v);
    const licHref = fam.licenseFile ? `${rootPrefix}licenses/${fam.licenseFile}` : `${rootPrefix}licenses/NOTICE`;

    if (creditText) {
      creditText.innerHTML = `<strong>${escapeHtml(name)}</strong> · ${I18N.by} ${escapeHtml(fam.author)}`;
    }
    if (creditLinks) {
      creditLinks.innerHTML =
        `<a href="${licHref}">${escapeHtml(fam.license)}</a>` +
        `<a href="${escapeHtml(fam.page)}" target="_blank" rel="noopener noreferrer">${I18N.project} ↗</a>`;
    }
    if (creditNote) {
      const notes = [];
      if (fam.license === 'CC-BY-SA-4.0') notes.push(I18N.shareAlike);
      if (notes.length) {
        creditNote.textContent = notes.join(' ');
        creditNote.hidden = false;
      } else {
        creditNote.textContent = '';
        creditNote.hidden = true;
      }
    }
    if (tryonHint) {
      if (isLocked) {
        tryonHint.textContent = I18N.lockedHint(name);
      } else if (isLive) {
        tryonHint.textContent = I18N.previewHint(name);
      } else {
        tryonHint.textContent = I18N.defaultHint;
      }
    }
  }

  function syncActiveHighlights(displayId) {
    const info = variantMap.get(displayId);
    const activeSlug = info ? info.fam.slug : null;
    if (featuredGrid) {
      featuredGrid.querySelectorAll('.feat-card').forEach((card) => {
        const on = card.dataset.id === displayId;
        card.classList.toggle('is-active', on);
        card.setAttribute('aria-pressed', String(lockedId === card.dataset.id));
      });
    }
    if (packsGrid) {
      packsGrid.querySelectorAll('.pack-card').forEach((card) => {
        const on = card.dataset.slug === activeSlug && (lockedId !== null || card.dataset.id === displayId);
        card.classList.toggle('is-active', Boolean(on && lockedId));
        const tryBtn = card.querySelector('.pack-try-btn');
        if (tryBtn) {
          const isThisLocked = lockedId === card.dataset.id;
          tryBtn.setAttribute('aria-pressed', String(isThisLocked));
          tryBtn.textContent = isThisLocked ? I18N.trying : I18N.tryOnPage;
        }
      });
    }
  }

  function previewPack(id) {
    activeId = id;
    renderRoleStrip(id);
    renderCredit(id, lockedId === id, true);
    applyCursorToPage(id);
    syncActiveHighlights(id);
  }

  function lockPack(id) {
    if (lockedId === id) {
      clearCursor();
      return;
    }
    lockedId = id;
    activeId = id;
    renderRoleStrip(id);
    renderCredit(id, true, true);
    applyCursorToPage(id);
    syncActiveHighlights(id);
  }

  function clearCursor() {
    lockedId = null;
    applyCursorToPage(null);
    renderRoleStrip(activeId);
    renderCredit(activeId, false, false);
    syncActiveHighlights(activeId);
  }

  function escapeHtml(str) {
    return String(str)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function shortLicense(lic) {
    return lic.replace('-only', '').replace('-or-later', '+');
  }

  /* Render featured 6 in the hero try-on island */
  function renderFeatured() {
    if (!featuredGrid) return;
    featuredGrid.innerHTML = data.featuredIds
      .map((id) => {
        const info = variantMap.get(id);
        if (!info) return '';
        const { fam } = info;
        const pixelClass = fam.style === 'pixel' ? ' class="is-pixel"' : '';
        return `<button type="button" class="feat-card" data-id="${id}" aria-pressed="false">
          <span class="feat-stage">
            <img src="${rootPrefix}assets/strips/${id}.webp" width="480" height="96" alt="${escapeHtml(fam.family)}" decoding="async"${pixelClass}>
          </span>
          <span class="feat-meta">
            <span class="feat-name">${escapeHtml(fam.family)}</span>
            <span class="feat-lic">${escapeHtml(shortLicense(fam.license))}</span>
          </span>
        </button>`;
      })
      .join('');

    featuredGrid.querySelectorAll('.feat-card').forEach((card) => {
      const id = card.dataset.id;
      card.addEventListener('pointerenter', (e) => {
        if (e.pointerType === 'mouse') {
          previewPack(id);
        }
      });
      card.addEventListener('focus', () => {
        if (!lockedId) previewPack(id);
      });
      card.addEventListener('click', () => {
        lockPack(id);
      });
    });

    featuredGrid.addEventListener('pointerleave', (e) => {
      if (e.pointerType === 'mouse') {
        if (lockedId) {
          activeId = lockedId;
          renderRoleStrip(lockedId);
          renderCredit(lockedId, true, true);
          applyCursorToPage(lockedId);
          syncActiveHighlights(lockedId);
        } else {
          applyCursorToPage(null);
          renderCredit(activeId, false, false);
          syncActiveHighlights(activeId);
        }
      }
    });
  }

  /* Render style filter groove */
  function renderFilters() {
    if (!filterGroove) return;
    const keys = ['all', 'minimal', 'classic', 'colourful', 'pixel', 'playful'];
    filterGroove.innerHTML = keys
      .map(
        (key) =>
          `<button type="button" data-style="${key}" aria-pressed="${key === currentFilter}">${I18N.styles[key]}</button>`
      )
      .join('');
    filterGroove.querySelectorAll('button').forEach((btn) => {
      btn.addEventListener('click', () => {
        currentFilter = btn.dataset.style;
        filterGroove.querySelectorAll('button').forEach((b) => {
          b.setAttribute('aria-pressed', String(b.dataset.style === currentFilter));
        });
        renderPacksGrid();
      });
    });
  }

  /* Render all 18 families */
  function renderPacksGrid() {
    if (!packsGrid) return;
    const shown =
      currentFilter === 'all'
        ? data.families
        : data.families.filter((f) => f.style === currentFilter);

    if (packsCount) {
      packsCount.textContent = I18N.familiesShown(shown.length);
    }

    packsGrid.innerHTML = shown
      .map((fam) => {
        const curId = selectedVariant.get(fam.slug) || fam.variants[0].id;
        const curV = fam.variants.find((x) => x.id === curId) || fam.variants[0];
        const pixelClass = fam.style === 'pixel' ? ' class="is-pixel"' : '';
        const licHref = fam.licenseFile ? `${rootPrefix}licenses/${fam.licenseFile}` : `${rootPrefix}licenses/NOTICE`;
        const isLocked = lockedId === curV.id;
        const swatchesHtml =
          fam.variants.length > 1
            ? `<div class="swatches">${fam.variants
                .map(
                  (v) =>
                    `<button type="button" class="swatch" data-slug="${fam.slug}" data-vid="${v.id}" style="background:${escapeHtml(v.swatch)}" aria-label="${escapeHtml(I18N.variantLabel(fam.family, v.variant))}" title="${escapeHtml(v.variant)}" aria-pressed="${v.id === curV.id}"></button>`
                )
                .join('')}</div>`
            : `<span class="pack-variant">${escapeHtml(I18N.styles[fam.style])}</span>`;

        const showVariantText = fam.variants.length > 1 ? escapeHtml(curV.variant) : '';

        return `<article class="pack-card${isLocked ? ' is-active' : ''}" data-slug="${fam.slug}" data-id="${curV.id}">
          <div class="pack-stage">
            <img src="${rootPrefix}assets/strips/${curV.id}.webp" width="480" height="96" loading="lazy" decoding="async" alt="${escapeHtml(displayName(fam, curV))}"${pixelClass}>
          </div>
          <div class="pack-top">
            <h3 class="pack-name">${escapeHtml(fam.family)}</h3>
            <span class="pack-variant">${showVariantText}</span>
          </div>
          <div class="pack-meta">
            <span>${I18N.by} ${escapeHtml(fam.author)}</span>
            <span><a href="${licHref}">${escapeHtml(fam.license)}</a> · <a href="${escapeHtml(fam.page)}" target="_blank" rel="noopener noreferrer">${I18N.project} ↗</a></span>
          </div>
          <div class="pack-foot">
            ${swatchesHtml}
            <button type="button" class="btn btn-soft pack-try-btn" data-try-id="${curV.id}" aria-pressed="${isLocked}">${isLocked ? I18N.trying : I18N.tryOnPage}</button>
          </div>
        </article>`;
      })
      .join('');

    packsGrid.querySelectorAll('.swatch').forEach((btn) => {
      btn.addEventListener('click', () => {
        const slug = btn.dataset.slug;
        const vid = btn.dataset.vid;
        selectedVariant.set(slug, vid);
        renderPacksGrid();
        if (lockedId && variantMap.get(lockedId)?.fam.slug === slug) {
          lockedId = vid;
          previewPack(vid);
        }
      });
    });

    packsGrid.querySelectorAll('.pack-try-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        lockPack(btn.dataset.tryId);
      });
    });
  }

  /* Downloads activation hook */
  function setupDownloads() {
    if (!RELEASES.published) return;
    document.querySelectorAll('[data-download]').forEach((el) => {
      const key = el.dataset.download;
      const url = RELEASES.urls[key];
      if (!url) return;
      el.setAttribute('href', url);
      el.removeAttribute('aria-disabled');
      el.removeAttribute('tabindex');
      el.textContent = I18N.downloadReady;
    });
    const banner = document.getElementById('release-banner');
    if (banner) banner.hidden = true;
  }

  /* Reset button & Escape shortcut */
  if (resetBtn) {
    resetBtn.addEventListener('click', clearCursor);
  }
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && (lockedId || cursorStyleEl.textContent)) {
      clearCursor();
    }
  });

  /* Init */
  updateThemeUI();
  renderFeatured();
  renderRoleStrip(activeId);
  renderCredit(activeId, false, false);
  renderFilters();
  renderPacksGrid();
  setupDownloads();
})();
