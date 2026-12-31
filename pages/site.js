const film = document.querySelector('#film video');
const toggle = document.getElementById('toggle');
let wanted = !matchMedia('(prefers-reduced-motion: reduce)').matches;

function update() {
  const label = () => { toggle.textContent = wanted ? 'Film anhalten' : 'Film abspielen'; };
  label();
  // Browsers may refuse to start it, for example to save power. Then the button says so.
  if (wanted) film.play().catch(() => { wanted = false; label(); });
  else film.pause();
}
toggle.hidden = false;
toggle.addEventListener('click', () => { wanted = !wanted; update(); });
update();

// One line at a time. Pressing it again stops it.
const voice = new Audio();
const lines = [...document.querySelectorAll('[data-line]')];
const speaking = (button) => { for (const b of lines) b.setAttribute('aria-pressed', String(b === button)); };
for (const button of lines) {
  button.addEventListener('click', () => {
    if (button.getAttribute('aria-pressed') === 'true') { voice.pause(); speaking(null); return; }
    voice.src = `assets/stimmen/${button.dataset.line}.m4a`;
    speaking(button);
    voice.play().catch(() => speaking(null));
  });
}
voice.addEventListener('ended', () => speaking(null));
