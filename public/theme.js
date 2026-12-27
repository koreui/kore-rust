// Se carga antes de pintar: aplica el tema elegido sin parpadeo. Va en un archivo porque la CSP no admite scripts en línea.
(function () {
    var theme = localStorage.getItem('theme');
    if (theme === 'light' || theme === 'dark') document.documentElement.style.colorScheme = theme;
})();
