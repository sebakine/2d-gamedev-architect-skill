// One night behind the whole page: the rooftop sky, drawn constellations and the camp aurora.
const night = document.querySelector('#night');
if (night) {
  const g = night.getContext('2d');
  const wide = matchMedia('(min-width: 941px)');
  const clamp = (n, a = 0, b = 1) => Math.max(a, Math.min(b, n));
  let seed = 3121;
  const rand = () => (seed = seed * 16807 % 2147483647) / 2147483647;
  const stars = Array.from({length: 210}, (_, i) => ({
    x: rand(), y: rand(), depth: .03 + rand() * .16, size: rand() < .8 ? 1 : 2,
    speed: .5 + rand() * 1.6, phase: rand() * 6.28, warm: rand() < .3, cross: i % 23 === 0
  }));
  // Points on a 100 x 100 grid, then the pairs to join in drawing order.
  const shapes = {
    cat: [[[14, 34], [20, 4], [42, 22], [62, 22], [82, 4], [88, 34], [84, 64], [66, 84], [38, 84], [18, 64],
      [36, 48], [66, 48], [46, 62], [56, 62], [51, 69]],
    [[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [5, 6], [6, 7], [7, 8], [8, 9], [9, 0], [12, 13], [13, 14], [14, 12]]],
    pad: [[[22, 26], [78, 26], [94, 46], [98, 76], [82, 80], [68, 62], [32, 62], [18, 80], [2, 76], [6, 46],
      [27, 36], [27, 52], [19, 44], [35, 44], [70, 48], [79, 39]],
    [[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [5, 6], [6, 7], [7, 8], [8, 9], [9, 0], [10, 11], [12, 13]]],
    compass: [[[50, 2], [59, 41], [98, 50], [59, 59], [50, 98], [41, 59], [2, 50], [41, 41], [50, 50]],
      [[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [5, 6], [6, 7], [7, 0], [0, 8], [8, 4]]],
    flag: [[[24, 98], [24, 4], [80, 20], [24, 42], [4, 98], [50, 98], [50, 80], [74, 80], [74, 62], [98, 62]],
      [[4, 0], [0, 1], [1, 2], [2, 3], [0, 5], [5, 6], [6, 7], [7, 8], [8, 9]]]
  };
  const figures = [...document.querySelectorAll('[data-stars]')].map(el => ({el, shape: shapes[el.dataset.stars], drawn: 0}));
  const veil = document.createElement('canvas');
  veil.width = 96;
  veil.height = 48;
  const v = veil.getContext('2d');
  let w = 0, h = 0, time = 4, last = 0, frame;

  function aurora(strength) {
    v.clearRect(0, 0, 96, 48);
    for (let x = 0; x < 96; x++) {
      const crest = 13 + 7 * Math.sin(x / 13 + time * .16) + 4 * Math.sin(x / 5.5 - time * .23);
      const glow = .5 + .5 * Math.sin(x / 7 + time * .5) * Math.sin(x / 17 - time * .2);
      const tone = v.createLinearGradient(0, crest - 10, 0, crest + 16);
      tone.addColorStop(0, '#8a7cf200');
      tone.addColorStop(.55, '#51d9be');
      tone.addColorStop(1, '#51d9be00');
      v.globalAlpha = .15 + .4 * glow;
      v.fillStyle = tone;
      v.fillRect(x, 0, 1, 48);
    }
    g.globalAlpha = strength;
    g.drawImage(veil, -w * .05, 0, w * 1.1, h * .62);
    g.globalAlpha = 1;
  }

  function draw(still) {
    const top = scrollY;
    const length = Math.max(1, document.documentElement.scrollHeight - innerHeight);
    g.clearRect(0, 0, w, h);
    const late = clamp((top / length - .62) / .3);
    if (late) aurora(late * .5);
    for (const s of stars) {
      const x = s.x * w;
      const y = ((s.y * h * 1.1 - top * s.depth) % (h * 1.1) + h * 1.1) % (h * 1.1) - h * .05;
      g.globalAlpha = (.3 + .6 * Math.abs(Math.sin(time * s.speed * .6 + s.phase))) * (wide.matches ? 1 : .45);
      g.fillStyle = s.warm ? '#ffe2ae' : '#f2f0ff';
      g.fillRect(Math.round(x), Math.round(y), s.size, s.size);
      if (s.cross) {
        g.globalAlpha *= .6;
        g.fillRect(Math.round(x) - 3, Math.round(y), 8, 1);
        g.fillRect(Math.round(x), Math.round(y) - 3, 1, 8);
      }
    }
    const fall = time % 9;
    if (!still && fall < 1.1) {
      const lane = Math.floor(time / 9) * .37 % 1;
      const x = w * (.95 - lane * .5) - fall * w * .34, y = h * (.08 + lane * .3) + fall * h * .2;
      const tail = g.createLinearGradient(x, y, x + w * .1, y - h * .06);
      tail.addColorStop(0, '#fff3d0');
      tail.addColorStop(1, '#fff3d000');
      g.globalAlpha = Math.sin(fall / 1.1 * Math.PI);
      g.strokeStyle = tail;
      g.lineWidth = 2;
      g.beginPath();
      g.moveTo(x, y);
      g.lineTo(x + w * .1, y - h * .06);
      g.stroke();
    }
    // Each constellation fills the empty space beside its heading and joins as it scrolls in.
    if (wide.matches) for (const figure of figures) {
      const box = figure.el.getBoundingClientRect();
      if (box.bottom < -120 || box.top > h + 60) continue;
      const size = 168;
      const x = Math.min(w - size - 24, box.left + figure.el.parentElement.clientWidth - size - 30);
      const y = box.top + box.height / 2 - size * .42;
      const goal = still ? 1 : clamp((h * .92 - box.top) / (h * .5));
      figure.drawn = still ? 1 : Math.max(figure.drawn, goal);
      const [points, lines] = figure.shape;
      const reach = figure.drawn * lines.length;
      const at = ([a, b]) => [x + a * size / 100, y + b * size / 100];
      g.strokeStyle = '#b9b0ff';
      g.lineWidth = 1;
      g.globalAlpha = .5;
      g.beginPath();
      lines.forEach(([from, to], i) => {
        const part = clamp(reach - i);
        if (!part) return;
        const [ax, ay] = at(points[from]), [bx, by] = at(points[to]);
        g.moveTo(ax, ay);
        g.lineTo(ax + (bx - ax) * part, ay + (by - ay) * part);
      });
      g.stroke();
      points.forEach((p, i) => {
        const [px, py] = at(p);
        g.globalAlpha = .65 + .35 * Math.sin(time * 1.4 + i);
        g.fillStyle = i % 4 ? '#fffaf0' : '#f4b859';
        g.fillRect(Math.round(px) - 1, Math.round(py) - 1, 3, 3);
        g.globalAlpha *= .5;
        g.fillRect(Math.round(px) - 4, Math.round(py), 9, 1);
        g.fillRect(Math.round(px), Math.round(py) - 4, 1, 9);
      });
    }
    g.globalAlpha = 1;
  }

  // Lumen leaves the rooftop, waits beside each heading and lights whatever you point at.
  const lumen = document.createElement('span');
  lumen.className = 'lumen-guide';
  lumen.setAttribute('aria-hidden', 'true');
  lumen.append(document.createElement('i'));
  document.body.append(lumen);
  const hero = document.querySelector('.hero'), camp = document.querySelector('.outro');
  const headings = [...document.querySelectorAll('main h2')].filter(el => !el.closest('dialog, .outro'));
  const pos = {x: innerWidth * .6, y: innerHeight * .4, vx: 0, vy: 0};
  let perch = null;
  function light(target) {
    if (target === perch) return;
    perch?.classList.remove('lit');
    perch = target;
    perch?.classList.add('lit');
  }
  document.addEventListener('pointerover', e => {
    if (e.pointerType !== 'touch') light(e.target.closest?.('[data-perch], .guide-link, .studies a, #cards a') ?? null);
  });
  document.addEventListener('focusin', e => {
    light(e.target.matches(':focus-visible') ? e.target.closest('[data-perch], .guide-link, .studies a, #cards a') : null);
  });

  function follow(dt) {
    const roof = hero.getBoundingClientRect();
    const away = roof.bottom < innerHeight * .45 && camp.getBoundingClientRect().top > innerHeight * .6;
    lumen.classList.toggle('flying', away && !document.querySelector('dialog[open]'));
    const size = lumen.offsetWidth;
    let x, y;
    const box = perch?.isConnected && wide.matches ? perch.getBoundingClientRect() : null;
    if (box && box.width && box.bottom > 80 && box.top < innerHeight) {
      x = box.right - size * .55;
      y = Math.max(74, box.top - size * .62);
    } else if (wide.matches) {
      let title = headings[0];
      for (const el of headings) if (el.getBoundingClientRect().top < innerHeight * .62) title = el;
      const near = title.getBoundingClientRect();
      const columns = title.closest('.chapter')?.getBoundingClientRect();
      // Two-column sections have no free space beside the title, so wait in the outer margin.
      x = columns ? columns.right + 6 : near.right + size * .15;
      y = clamp(near.top - size * .2, 84, innerHeight * .6);
      x = Math.min(x, innerWidth - size - 12);
      // Without a heading in view, hover in the margin instead of covering the text.
      if (near.bottom < 84) x = innerWidth - size - 10;
    } else {
      x = innerWidth - size - 8;
      y = innerHeight - size - 16;
    }
    if (!away) {
      const sky = hero.querySelector('.vista').getBoundingClientRect();
      x = roof.bottom > 0 ? sky.left + sky.width * .6 : x;
      y = roof.bottom > 0 ? sky.top + sky.height * .4 : y;
    }
    for (let left = Math.min(dt, .08); left > 0; left -= .016) {
      const step = Math.min(left, .016);
      pos.vx += ((x - pos.x) * 42 - pos.vx * 11) * step;
      pos.vy += ((y - pos.y) * 42 - pos.vy * 11) * step;
      pos.x += pos.vx * step;
      pos.y += pos.vy * step;
    }
    const bob = Math.sin(time * 2.1) * 5;
    lumen.style.transform = `translate3d(${pos.x.toFixed(1)}px,${(pos.y + bob).toFixed(1)}px,0) rotate(${clamp(pos.vx / 45, -20, 20).toFixed(1)}deg)`;
  }

  const isStill = () => document.body.classList.contains('still');
  function tick(now) {
    frame = requestAnimationFrame(tick);
    if (now - last < 15) return;
    const dt = Math.min(.1, (now - last) / 1000);
    last = now;
    time += dt;
    draw(false);
    follow(dt);
  }
  let queued;
  function once() {
    if (queued) return;
    queued = true;
    requestAnimationFrame(() => {
      queued = false;
      if (!isStill()) return;
      draw(true);
      lumen.classList.remove('flying');
    });
  }
  function sync() {
    cancelAnimationFrame(frame);
    if (document.hidden) return;
    if (isStill()) once();
    else frame = requestAnimationFrame(tick);
  }
  function resize() {
    w = night.width = innerWidth;
    h = night.height = innerHeight;
    if (isStill()) once();
  }
  addEventListener('resize', resize);
  addEventListener('scroll', () => {if (isStill()) once();}, {passive: true});
  document.addEventListener('visibilitychange', sync);
  let wasStill = isStill();
  new MutationObserver(() => {
    if (wasStill === isStill()) return;
    wasStill = isStill();
    sync();
  }).observe(document.body, {attributeFilter: ['class']});
  resize();
  sync();
}

// Example requests. Every answer stays readable as plain HTML when scripts are off.
const talk = document.querySelector('.talk');
if (talk) {
  const answers = [...talk.querySelectorAll('.answer')];
  const tabs = document.createElement('div');
  tabs.className = 'asks';
  tabs.setAttribute('role', 'tablist');
  tabs.setAttribute('aria-labelledby', 'ask-title');
  const buttons = answers.map((answer, i) => {
    const said = answer.querySelector('.said');
    const tab = document.createElement('button');
    tab.type = 'button';
    tab.id = 'ask-' + i;
    tab.setAttribute('role', 'tab');
    tab.setAttribute('aria-controls', answer.id = 'answer-' + i);
    tab.textContent = said.dataset.short;
    answer.setAttribute('role', 'tabpanel');
    answer.setAttribute('aria-labelledby', tab.id);
    tabs.append(tab);
    return tab;
  });
  const choose = (index, focus) => {
    buttons.forEach((tab, i) => {
      tab.setAttribute('aria-selected', String(i === index));
      tab.tabIndex = i === index ? 0 : -1;
      answers[i].hidden = i !== index;
    });
    if (focus) buttons[index].focus();
  };
  buttons.forEach((tab, i) => {
    tab.onclick = () => choose(i);
    tab.onkeydown = e => {
      const next = {ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: buttons.length - 1}[e.key];
      if (next === undefined) return;
      e.preventDefault();
      choose((next + buttons.length) % buttons.length, true);
    };
  });
  talk.prepend(tabs);
  talk.classList.add('ready');
  choose(0);
}
