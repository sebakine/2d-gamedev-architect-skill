const es = document.documentElement.lang === 'es';
const search = document.querySelector('#filter');
const cards = [...document.querySelectorAll('#cards a')];
const normalize = value => value.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().trim();
document.querySelector('#search').hidden = false;
search.oninput = () => {
  const query = normalize(search.value);
  let visible = 0;
  for (const card of cards) {
    card.hidden = !normalize(card.textContent).includes(query);
    if (!card.hidden) visible++;
  }
  document.querySelector('#count').textContent = visible + ' / ' + cards.length;
  document.querySelector('#empty').hidden = visible !== 0;
};
const scene = document.querySelector('#scene');
for (const thumb of document.querySelectorAll('.gallery a')) {
  thumb.onclick = event => {
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    document.querySelector('.gallery [aria-current]').removeAttribute('aria-current');
    thumb.setAttribute('aria-current', 'true');
    document.querySelector('#full').href = scene.src = thumb.href;
    scene.alt = thumb.getAttribute('aria-label');
  };
}
const liveStatus = document.querySelector('#copy-status');
const copyTimers = new WeakMap();
const originals = new WeakMap();
let lastAnnouncement = '';
for (const button of document.querySelectorAll('button[command="--copy"]')) {
  originals.set(button, button.textContent);
  button.hidden = false;
}
function announce(message) {
  if (!liveStatus) return;
  let text = message;
  if (text === lastAnnouncement) text += '\u00A0';
  lastAnnouncement = text;
  liveStatus.textContent = '';
  requestAnimationFrame(() => { liveStatus.textContent = text; });
}
async function runCopy(button, targetEl) {
  const original = originals.get(button) || button.textContent;
  const text = targetEl.textContent.trim();
  clearTimeout(copyTimers.get(button));
  button.removeAttribute('data-copied');
  button.removeAttribute('data-failed');
  let label;
  try {
    await navigator.clipboard.writeText(text);
    if (targetEl.textContent.trim() !== text) return;
    label = es ? 'Copiado' : 'Copied';
    button.setAttribute('data-copied', '');
    if (targetEl.id === 'install-cmd') targetEl.dispatchEvent(new Event('install-copied'));
  } catch {
    if (targetEl.textContent.trim() !== text) return;
    const range = document.createRange();
    range.selectNodeContents(targetEl);
    const selection = window.getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
    label = es ? 'Copia manual' : 'Copy manually';
    button.setAttribute('data-failed', '');
  }
  button.textContent = label;
  const dialog = button.closest('dialog');
  if (dialog) dialog.querySelector('[role=status]').textContent = label;
  else announce(label);
  copyTimers.set(button, setTimeout(() => {
    button.textContent = original;
    button.removeAttribute('data-copied');
    button.removeAttribute('data-failed');
  }, 2200));
}
if ('CommandEvent' in window) {
  document.addEventListener('command', event => {
    if (event.command !== '--copy' || !event.source || !event.target) return;
    runCopy(event.source, event.target);
  }, true);
} else {
  document.addEventListener('click', event => {
    if (event.defaultPrevented) return;
    const button = event.target.closest('button[command="--copy"]');
    if (!button) return;
    const target = document.getElementById(button.getAttribute('commandfor'));
    if (target) runCopy(button, target);
  });
}
const formats = document.querySelector('.formats');
const collection = document.querySelector('.collection');
formats.hidden = false;
for (const [index, button] of [...formats.children].entries()) {
  const selectFormat = () => {
    for (const option of formats.children) option.setAttribute('aria-pressed', String(button === option));
    collection.classList.toggle('mobile-art', index === 1);
    for (const card of collection.children) {
      const plate = card.querySelector('.plate');
      const image = plate.querySelector('img');
      plate.href = image.src = index ? card.querySelector('.portrait').href : image.dataset.desktop;
      image.width = index ? 1080 : 1920;
      image.height = index ? 1920 : 1080;
    }
  };
  button.onclick = () => {
    if (button.getAttribute('aria-pressed') === 'true') return;
    if (document.startViewTransition && !document.body.classList.contains('still')) {
      document.startViewTransition(selectFormat);
    } else selectFormat();
  };
}
for (const image of collection.querySelectorAll('img')) image.dataset.desktop = image.src;

// The illustrated concepts and their acceptance checks also work as plain HTML.
const builder = document.querySelector('#builder');
if (typeof builder?.showModal === 'function') {
  const engine = builder.querySelector('#engine-choice');
  const device = builder.querySelector('#device-choice');
  const goal = builder.querySelector('#goal-choice');
  const twist = builder.querySelector('#twist');
  const copy = builder.querySelector('#copy-game');
  const status = builder.querySelector('[role=status]');
  const hint = status.textContent;
  const drafts = new Map();
  const galleryDevice = () => collection.classList.contains('mobile-art') ? 'mobile' : 'desktop';
  let selected;

  function preview() {
    const mobile = device.value === 'mobile';
    const controls = mobile
      ? (es ? 'Móvil 9:16 con controles táctiles.' : 'Mobile 9:16 with touch controls.')
      : (es ? 'Escritorio 16:9 con teclado.' : 'Desktop 16:9 with keyboard controls.');
    const platform = engine.value === 'auto'
      ? (es ? 'Recomienda un motor y explica por qué.' : 'Recommend an engine and explain why.')
      : (es ? 'Motor elegido: ' : 'Chosen engine: ') + engine.value + '.';
    const [route, task] = {
      idea: ['pitch', es ? 'Resume la primera partida y cómo reintentar. Sin programar.' : 'Describe the first round and how to retry. No code yet.'],
      plan: ['plan', es ? 'Planifica cuatro horas. Reserva una para pruebas y dime qué recortar. Sin programar.' : 'Plan four hours. Reserve one for testing and tell me what to cut. No code yet.'],
      build: ['prototype', es ? 'Construye una escena jugable. Respeta el proyecto existente. Explica cómo jugar y distingue las pruebas realizadas de las pendientes.' : 'Build one playable scene. Respect the existing project. Explain how to play and separate completed checks from untested behavior.']
    }[goal.value];
    const extra = twist.value.trim();
    const check = selected.querySelector('.check').textContent;
    const parts = [
      (es ? 'Usa' : 'Use') + ' GDA /' + route + '.',
      platform, controls, selected.querySelector('.loop').textContent,
      extra && (es ? 'Mi variante: ' : 'My twist: ') + extra,
      goal.value === 'build' ? check : (es ? 'Prueba prevista: ' : 'Planned test: ') + check,
      task
    ];
    builder.querySelector('#game-prompt').textContent = parts.filter(Boolean).join(' ');
    clearTimeout(copyTimers.get(copy));
    copy.textContent = originals.get(copy);
    copy.removeAttribute('data-copied');
    copy.removeAttribute('data-failed');
    status.textContent = hint;
  }

  for (const card of collection.children) {
    const button = card.querySelector('.design');
    button.hidden = false;
    card.querySelector('.idea').hidden = true;
    button.onclick = () => {
      selected = card;
      const draft = drafts.get(card);
      engine.value = draft?.engine ?? card.querySelector('small').textContent;
      device.value = draft?.format === galleryDevice() ? draft.device : galleryDevice();
      goal.value = draft?.goal ?? 'idea';
      twist.value = draft?.twist ?? '';
      twist.placeholder = button.dataset.example;
      builder.querySelector('#game-title').textContent = button.dataset.name;
      builder.querySelector('.brief img').src = card.querySelector('img').dataset.desktop;
      builder.querySelector('.concept').textContent = card.querySelector('.loop').textContent;
      builder.querySelector('.proof').textContent = card.querySelector('.check').textContent;
      preview();
      builder.showModal();
      builder.scrollTop = 0;
    };
  }
  builder.addEventListener('input', preview);
  builder.querySelector('.dismiss').onclick = () => builder.close();
  builder.addEventListener('close', () => {
    drafts.set(selected, {
      engine: engine.value, goal: goal.value, twist: twist.value,
      format: galleryDevice(), device: device.value
    });
  });
}
