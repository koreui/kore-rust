// Se carga antes de pintar: aplica el tema elegido sin parpadeo. Va en un archivo porque la CSP no admite scripts en línea.
(function () {
    var saved = null;
    try {
        saved = localStorage.getItem('kore-theme');
    } catch (e) {}
    var theme = saved || 'system';
    if (theme === 'system') theme = matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
    document.documentElement.classList.toggle('dark', theme === 'dark');
    document.documentElement.setAttribute('data-theme', theme);
})();
