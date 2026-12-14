// Theme, density, crawl dialog and toast lifetime. Chart boot lives in the product page.
(() => {
  const root = document.documentElement;
  document.querySelectorAll('[data-theme-toggle]').forEach((button) => {
    button.addEventListener('click', () => {
      root.classList.toggle('dark');
      localStorage.setItem('theme', root.classList.contains('dark') ? 'dark' : 'light');
      if (document.getElementById('price-chart')) location.reload();
    });
  });

  const dialog = document.getElementById('crawl-dialog');
  document.querySelectorAll('[data-crawl-open]').forEach((button) => {
    button.addEventListener('click', () => dialog?.showModal());
  });
  document.querySelectorAll('[data-crawl-close]').forEach((button) => {
    button.addEventListener('click', () => dialog?.close());
  });
  document.addEventListener('htmx:afterRequest', (event) => {
    if (event.detail?.elt?.matches?.('[data-crawl-form]') && event.detail.successful) {
      dialog?.close();
      event.detail.elt.reset();
    }
  });

  document.addEventListener('htmx:afterSwap', (event) => {
    const target = event.detail?.target;
    if (!target) return;
    const toast = target.id === 'toast' ? target.querySelector('[data-toast]:last-child') : null;
    if (toast) setTimeout(() => toast.remove(), 7000);
  });
})();
