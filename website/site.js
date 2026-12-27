const root = document.documentElement;

for (const button of document.querySelectorAll('[data-copy]')) {
  button.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(button.dataset.copy);
      button.textContent = 'Copied';
    } catch {
      button.textContent = 'Select and copy';
    }
    setTimeout(() => { button.textContent = 'Copy'; }, 1600);
  });
}

document.querySelector('#theme').addEventListener('click', () => {
  const light = root.dataset.theme
    ? root.dataset.theme === 'light'
    : matchMedia('(prefers-color-scheme: light)').matches;
  root.dataset.theme = light ? 'dark' : 'light';
  try { localStorage.setItem('oldowan-theme', root.dataset.theme); } catch {}
});

// The second notch: unroll the candidate source, then wait for an answer.
const exhibit = document.querySelector('#exhibit');
const ask = document.querySelector('#ask');
const verdict = document.querySelector('#verdict');

function setOpen(open) {
  exhibit.classList.toggle('open', open);
  ask.setAttribute('aria-expanded', String(open));
  ask.hidden = open;
}

ask.addEventListener('click', () => {
  verdict.textContent = '';
  setOpen(true);
  document.querySelector('#preview pre').focus({ preventScroll: true });
  exhibit.scrollIntoView({ block: 'start' });
});

function answer(message) {
  setOpen(false);
  verdict.textContent = message;
  ask.focus();
}

document.querySelector('#keep').addEventListener('click', () =>
  answer('Kept. The preview changed nothing: howler stays at a41d9e2.'));
document.querySelector('#accept').addEventListener('click', () =>
  answer('In a real terminal you would now run update with that revision and --yes. Read before you do.'));

const demo = document.querySelector('#demo');
if (!matchMedia('(prefers-reduced-motion: reduce)').matches) demo.play().catch(() => {});
