// The browser wears the pointers itself. Hotspots are those of the drawings at 48 pixels.
const hot = { arrow: [7, 4, 'default'], hand: [16, 4, 'pointer'], ibeam: [24, 24, 'text'], wait: [24, 24, 'wait'], sizeall: [24, 24, 'move'] };
const base = document.currentScript.dataset.assets;
const buttons = document.querySelectorAll('.colours button');
function wear(colour) {
  document.querySelectorAll('[data-pointer]').forEach(place => {
    const role = place.dataset.pointer, [x, y, plain] = hot[role];
    place.style.cursor = `url("${base}${colour}-${role}-48.png") ${x} ${y}, ${plain}`;
  });
  document.querySelectorAll('.touch img').forEach(img => { img.src = `${base}${colour}-${img.dataset.role}-96.png`; });
  buttons.forEach(b => b.setAttribute('aria-pressed', String(b.dataset.colour === colour)));
}
buttons.forEach(b => b.addEventListener('click', () => wear(b.dataset.colour)));
wear('teal');
