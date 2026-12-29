// Turns the "latest" link into a version picker. URLs resolve against this
// script, so frozen pages one directory down read the same current list.
const base = document.currentScript.src;
const box = document.querySelector('#version');

fetch(new URL('docs/versions.json', base))
  .then((response) => (response.ok ? response.json() : Promise.reject()))
  .then(({ versions }) => {
    if (!versions.length) return;
    const select = document.createElement('select');
    for (const version of ['latest', ...versions]) {
      const path = version === 'latest' ? 'docs.html' : `docs/${version}.html`;
      const option = new Option(version, new URL(path, base).href);
      option.selected = version === box.dataset.current;
      select.add(option);
    }
    select.addEventListener('change', () => { location.href = select.value; });
    const label = document.createElement('label');
    label.append('Version ', select);
    box.replaceChildren(label);
  })
  .catch(() => {}); // The plain link stays.
