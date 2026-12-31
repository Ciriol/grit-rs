// Sélecteur de langue du site grit-rs : mémorise le choix et marque le lien actif.
(function () {
  var KEY = 'grit-site-lang';
  var links = document.querySelectorAll('.langs a[data-lang]');
  var current = document.documentElement.lang || 'en';
  links.forEach(function (a) {
    if (a.getAttribute('data-lang') === current) a.classList.add('active');
    a.addEventListener('click', function () {
      try { localStorage.setItem(KEY, a.getAttribute('data-lang')); } catch (e) {}
    });
  });
})();
