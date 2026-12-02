/* Renders the project listings on this page. Classic script (no modules)
   so it also works over file://. */
(function () {
  'use strict';

  var PROJECTS_URL = 'https://hieudoanm.github.io/projects/';

  var CONTRIB = {
    slug: 'opensesame',
    title: 'OpenSesame',
    about: 'Open-source experiment builder for psychology and neuroscience',
    prs: [
      {
        label: 'PR #837',
        url: 'https://github.com/open-cogsci/OpenSesame/pull/837',
        text: '— added a macOS installer script for Apple Silicon',
      },
      {
        label: 'PR #838',
        url: 'https://github.com/open-cogsci/OpenSesame/pull/838',
        text: '— fixed the help extension/plugin commands in the embedded browser',
      },
      {
        label: 'PR #839',
        url: 'https://github.com/open-cogsci/OpenSesame/pull/839',
        text: '— added GitHub Actions CI: pytest matrix and codespell',
      },
      {
        label: 'PR #841',
        url: 'https://github.com/open-cogsci/OpenSesame/pull/841',
        text: '— fixed General-tab checkboxes saved as booleans instead of yes/no strings',
      },
      {
        label: 'PR #842',
        url: 'https://github.com/open-cogsci/OpenSesame/pull/842',
        text: '— added headless regression tests for response, feedback and sound items',
      },
      {
        label: 'PR #843',
        url: 'https://github.com/open-cogsci/OpenSesame/pull/843',
        text: '— added GUI widget tests and fixed a bad notify() call in QtItemStore',
      },
    ],
  };

  function el(tag, className, text) {
    var node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
  }

  function extLink(className, href, text) {
    var a = el('a', className, text);
    a.href = href;
    a.target = '_blank';
    a.rel = 'noopener noreferrer';
    return a;
  }

  function radio(id, name) {
    var input = document.createElement('input');
    input.className = 'sr-only';
    input.type = 'checkbox';
    input.name = name;
    input.id = id;
    return input;
  }

  function contribItem(c) {
    var li = document.createElement('li');
    li.appendChild(radio('acc-' + c.slug, 'acc-contrib'));

    var card = el('div', 'card glass');
    var body = el('div', 'card-body');

    var head = el('div', 'card-head');
    var title = el('label', 'card-title', c.title);
    title.setAttribute('for', 'acc-' + c.slug);
    head.appendChild(title);
    head.appendChild(el('span', 'card-about', c.about));
    body.appendChild(head);

    var desc = el('div', 'card-desc');
    var list = document.createElement('ul');
    c.prs.forEach(function (pr) {
      var item = document.createElement('li');
      item.appendChild(extLink('', pr.url, pr.label));
      item.appendChild(document.createTextNode(' ' + pr.text));
      list.appendChild(item);
    });
    desc.appendChild(list);
    body.appendChild(desc);

    card.appendChild(body);
    li.appendChild(card);
    return li;
  }

  function projectsCard() {
    var li = document.createElement('li');
    var card = el('div', 'card glass');
    var body = el('div', 'card-body');

    var head = el('div', 'card-head');
    head.appendChild(el('span', 'card-title', 'Projects'));
    head.appendChild(
      el('span', 'card-about', '30 apps across data science, applications, showcase, and companions')
    );
    body.appendChild(head);

    var desc = el('div', 'card-desc');
    desc.textContent =
      'The full project catalog — screenshots, descriptions, and links — lives on the site.';
    body.appendChild(desc);

    var actions = el('span', 'card-actions');
    actions.appendChild(extLink('visit', PROJECTS_URL, 'Browse projects'));
    body.appendChild(actions);

    card.appendChild(body);
    li.appendChild(card);
    return li;
  }

  var searchInput = document.getElementById('app-search');

  var contribHaystack =
    (CONTRIB.title + ' ' + CONTRIB.about + ' ' + CONTRIB.slug).toLowerCase() +
    CONTRIB.prs
      .map(function (pr) {
        return (pr.label + ' ' + pr.text).toLowerCase();
      })
      .join(' ');

  var minorItems = Array.prototype.slice.call(
    document.querySelectorAll('.minor-list li')
  );
  var miniCountEl = document.getElementById('mini-count');
  if (miniCountEl) miniCountEl.textContent = '(' + minorItems.length + ')';

  function sectionOf(listId) {
    var list = document.getElementById(listId);
    return list ? list.closest('section') : null;
  }

  function applySearch() {
    var q = searchInput ? searchInput.value.trim().toLowerCase() : '';

    // Open Contribution: single card, hide the whole section on no match.
    var contribSection = sectionOf('contrib-list');
    if (contribSection) {
      var showContrib = !q || contribHaystack.indexOf(q) !== -1;
      contribSection.hidden = !showContrib;
    }

    // Projects card: static, hide on no match.
    var projectsSection = sectionOf('projects-list');
    if (projectsSection) {
      projectsSection.hidden = q !== '' && 'projects'.indexOf(q) === -1;
    }

    // Minor Apps: static list, filter items and hide section if none match.
    var minorSection = document.querySelector(
      'section[aria-labelledby="mini"]'
    );
    var minorVisible = 0;
    minorItems.forEach(function (li) {
      var show = !q || li.textContent.toLowerCase().indexOf(q) !== -1;
      li.hidden = !show;
      if (show) minorVisible++;
    });
    if (minorSection) minorSection.hidden = q !== '' && minorVisible === 0;
  }

  if (searchInput) {
    searchInput.addEventListener('input', applySearch);
  }

  // Theme toggle — flips data-theme on <html>, persists to localStorage.
  var themeToggle = document.getElementById('theme-toggle');
  if (themeToggle) {
    themeToggle.addEventListener('click', function () {
      var next =
        document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
      document.documentElement.dataset.theme = next;
      try {
        localStorage.setItem('theme', next);
      } catch (e) {}
      var meta = document.querySelector(
        'meta[name="theme-color"]:not([media])'
      );
      if (meta)
        meta.setAttribute('content', next === 'dark' ? '#0f1115' : '#0d9488');
    });
  }

  // Glass mode toggle — flips data-glass on <html>, persists to localStorage.
  var glassToggle = document.getElementById('glass-toggle');
  if (glassToggle) {
    glassToggle.addEventListener('click', function () {
      var next =
        document.documentElement.dataset.glass === 'flat' ? 'liquid' : 'flat';
      document.documentElement.dataset.glass = next;
      try {
        localStorage.setItem('glass', next);
      } catch (e) {}
    });
  }

  // Liquid glass: animate the SVG turbulence for a subtle liquid shimmer and
  // track the pointer so the specular highlight follows the cursor.
  var glassNoise = document.getElementById('liquid-noise');
  var glassReduced =
    window.matchMedia &&
    window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (glassNoise && !glassReduced) {
    var glassT0 = performance.now();
    (function animateGlass(now) {
      if (document.documentElement.dataset.glass === 'flat') {
        requestAnimationFrame(animateGlass);
        return;
      }
      var t = (now - glassT0) / 1000;
      glassNoise.setAttribute(
        'baseFrequency',
        (0.01 + Math.sin(t * 0.5) * 0.002).toFixed(4) +
          ' ' +
          (0.016 + Math.cos(t * 0.37) * 0.003).toFixed(4)
      );
      requestAnimationFrame(animateGlass);
    })(glassT0);
  }

  var glassPx = 0.5;
  var glassPy = 0.1;
  var glassRaf = null;
  window.addEventListener(
    'pointermove',
    function (e) {
      glassPx = e.clientX / window.innerWidth;
      glassPy = e.clientY / window.innerHeight;
      if (glassRaf) return;
      glassRaf = requestAnimationFrame(function () {
        glassRaf = null;
        var style = document.documentElement.style;
        style.setProperty('--px', (glassPx * 100).toFixed(1) + '%');
        style.setProperty('--py', (glassPy * 100).toFixed(1) + '%');
      });
    },
    { passive: true }
  );

  var contribList = document.getElementById('contrib-list');
  if (contribList) contribList.appendChild(contribItem(CONTRIB));
  var projectsList = document.getElementById('projects-list');
  if (projectsList) projectsList.appendChild(projectsCard());
  applySearch();
})();
