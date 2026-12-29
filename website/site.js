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

const tabs = [...document.querySelectorAll('[role=tab]')];

function select(tab) {
  for (const other of tabs) {
    const active = other === tab;
    other.setAttribute('aria-selected', String(active));
    other.tabIndex = active ? 0 : -1;
    document.getElementById(other.getAttribute('aria-controls')).classList.toggle('on', active);
  }
}

tabs.forEach((tab, index) => {
  // Roles are added here so the no-JS page stays a plain list of sections.
  document.getElementById(tab.getAttribute('aria-controls')).setAttribute('role', 'tabpanel');
  tab.addEventListener('click', () => select(tab));
  tab.addEventListener('keydown', (event) => {
    const next = {
      ArrowDown: index + 1, ArrowRight: index + 1,
      ArrowUp: index - 1, ArrowLeft: index - 1,
      Home: 0, End: tabs.length - 1,
    }[event.key];
    if (next === undefined) return;
    event.preventDefault();
    const target = tabs[(next + tabs.length) % tabs.length];
    select(target);
    target.focus();
  });
});

// Narrow screens lay the rail out horizontally.
const narrow = matchMedia('(max-width: 860px)');
const orient = () => document.querySelector('[role=tablist]')
  .setAttribute('aria-orientation', narrow.matches ? 'horizontal' : 'vertical');
narrow.addEventListener('change', orient);
orient();

const accept = document.querySelector('#accept');
const accepted = document.querySelector('#accepted');
const verdict = document.querySelector('#verdict');

accept.addEventListener('click', () => {
  accepted.hidden = false;
  accept.disabled = true;
  document.querySelector('#keep').textContent = 'Reset example';
  verdict.textContent = 'Accepted in this example. logwatch now points at c7708bf.';
});

document.querySelector('#keep').addEventListener('click', (event) => {
  const reset = accept.disabled;
  accepted.hidden = true;
  accept.disabled = false;
  event.currentTarget.textContent = 'Keep a41d9e2';
  verdict.textContent = reset ? '' : 'Kept. The preview changed nothing: logwatch stays at a41d9e2.';
});

const log = document.querySelector('#log');
if (!matchMedia('(prefers-reduced-motion: reduce)').matches) {
  const observer = new IntersectionObserver(([entry]) => {
    if (!entry.isIntersecting) return;
    observer.disconnect();
    // Already on screen at load: leave it as is instead of hiding it again.
    if (performance.now() > 500) log.classList.add('play');
  }, { threshold: 0.3 });
  observer.observe(log);
}
