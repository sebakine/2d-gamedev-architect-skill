// Source coordinates in the 1254px transparent atlas. Each part rotates about its joint.
function companions(g,t,camp,{rig,nap},light,dot,rand,reaction={}){
  const {lookX=0,lookY=0,elapsed=Infinity}=reaction;
  const progress=camp?1:Math.min(1,elapsed/1.65);
  const cheer=progress<1?Math.sin(progress*Math.PI):0;
  const hop=elapsed>.12 && elapsed<.72 ? (elapsed-.12)/.60 : 0;
  const height=camp?0:4*hop*(1-hop)*52;
  const {sin,cos,PI}=Math;
  const breath=sin(t*(camp?1.48:2.13))+.14*sin(t*4.26);
  const shadow=(x,y,w)=>{
    g.save();
    g.translate(x,y);
    g.scale(1,.125);
    light(0,0,w,'#160919ff');
    light(0,0,w*.85,'#1c0a1cef');
    g.restore();
  };
  if(camp){
    shadow(1138,803,240);
    // The sleeping pose rests on the tail as the back rises.
    g.save();
    g.translate(1140,821);
    g.rotate(.009*breath);
    g.drawImage(nap,-228,-234-5*breath,456,234+5*breath);
    g.restore();
  }else{
    shadow(1320,783,222-height*.62);
    g.save();
    g.translate(0,-height);
    // Base of the tail stays behind the haunch. The tip flicks in short bursts.
    const flick=Math.pow(Math.max(0,cos(1.15*t)),6);
    g.save();
    g.translate(1363,759);
    g.rotate(-.16+.13*sin(t*1.65)+.16*flick*sin(8*t)-.23*cheer);
    g.drawImage(rig,60,663,524,537,-22,-152,177,181);
    g.restore();

    // Pin the paws to the tiles. The scarf and chest rise on the inhale.
    const lift=4*breath+cheer*6;
    g.drawImage(rig,650,437,577,119,1158,732,288.5,59.5);
    g.drawImage(rig,650,55,577,386,1158,541-lift,288.5,193+lift);
    g.save();
    g.translate(1264+lookX*8,555-lift+lookY*5);
    g.rotate(.048*sin(t*1.18-.6)+.025*sin(t*2.4)+lookX*.15-lookY*.13-.11*cheer);
    g.scale(.46,.46);
    g.translate(-300,-500);
    g.drawImage(rig,0,0,620,578,0,0,620,578);

    // Asymmetric closing and opening time, with an occasional double blink.
    const phase=t%7.3;
    const blink=Math.max(cheer>.79?1:0,...[1.62,4.72,5.08].map(at=>{
      const d=phase-at;
      return Math.max(0,Math.min(1,1.38-Math.abs(d)/(d<0?.086:.137)));
    }));
    if(blink>0){
      // Paint lids along the two different eye contours in head coordinates.
      for(const [x,y,w,h,angle] of [[197,297,34,42,.28],[346,344,58,45,.32]]){
        g.save();
        g.translate(x,y);
        g.rotate(angle);
        const color=g.createLinearGradient(0,-h,0,h);
        color.addColorStop(0,'#fa8a31');
        color.addColorStop(1,'#ffce87');
        g.fillStyle=color;
        const edge=-h+blink*h*1.46;
        const side=-h*.28+blink*h*.34;
        g.beginPath();
        g.moveTo(-w-6,side);
        g.bezierCurveTo(-w,-h*1.8,w,-h*1.8,w+6,side);
        g.quadraticCurveTo(0,2*edge-side,-w-6,side);
        g.fill();
        g.beginPath();
        g.moveTo(-w-6,side);
        g.quadraticCurveTo(0,h*2.44,w+6,side);
        g.quadraticCurveTo(0,h*(2.44-1.58*blink),-w-6,side);
        g.fillStyle='#ffcb83';
        g.fill();
        g.beginPath();
        g.moveTo(-w-6,side);
        g.quadraticCurveTo(0,2*edge-side,w+6,side);
        g.strokeStyle='#39151c';
        g.lineWidth=9;
        g.stroke();
        g.restore();
      }
    }
    g.restore();
    light(1275,582-lift,17+25*cheer,'#ffdd8370');
    g.restore();
  }

  // Bank into the turn. Thruster glow and particles share the local flight frame.
  const speed=camp?.83:1.25;
  const a=t*speed;
  const x=camp?925+49*sin(a):1028+47*sin(a)+38*cheer*sin(2*PI*progress);
  const y=camp?522+18*sin(2*a)+8*cos(3*a):399+27*sin(2*a)+11*cos(3*a)-96*cheer;
  g.save();
  g.translate(x,y);
  g.rotate(.087*cos(a)+.022*sin(a*3)+.41*cheer*sin(4*PI*progress));
  const scale=camp?.28:.335;
  g.scale(scale,scale);
  light(28,187,171,'#43ffe448');
  for(let i=0;i<22;i++){
    const age=(t*1.8+rand())%1;
    g.globalAlpha=1-age;
    dot(25+(rand()-.5)*116*(1-age)-age*42*cos(a),197+190*age,6,11,'#91ffec');
  }
  g.globalAlpha=1;
  g.drawImage(rig,645,641,556,560,-278,-280,556,560);
  light(-22,-229,74+17*sin(t*6),'#53ffdaa8');
  light(25,192,101+14*sin(t*9)+90*cheer,'#53ffdc8f');
  g.restore();
  if(cheer){
    g.save();
    g.globalAlpha=Math.min(1,cheer*3);
    // Two pixel hearts rise from the characters while a ring of sparks expands.
    for(const [cx,cy,color] of [[x,y-100,'#66ffdf'],[1260,340-height,'#ff636b']]){
      const top=cy-progress*97;
      light(cx,top,55,color+'62');
      ['0110110','1111111','1111111','0111110','0011100','0001000'].forEach((row,j)=>{
        for(let i=0;i<7;i++) if(row[i]==='1') dot(cx+(i-3)*6,top+j*6,6,6,i===1&&j===1?'#fff':color);
      });
      for(let i=0;i<12;i++){
        const angle=i*PI/6+progress*.5;
        const r=34+progress*100;
        const px=cx+r*cos(angle),py=top+r*sin(angle)+progress*progress*46;
        dot(px-5,py,13,3,'#ffe588');
        dot(px,py-5,3,13,'#fff7c7');
      }
    }
    g.restore();
  }
}


// Transparent effects over a fixed 16:9 illustration. Coordinates use the artboard.
function nightSky(g, t, camp, sprites, reaction) {
  const sin = Math.sin;
  let seed = 794;
  const rand = () => (seed = seed * 16807 % 2147483647) / 2147483647;
  const dot = (x,y,w,h,color) => {
    g.fillStyle = color;
    g.fillRect(Math.round(x), Math.round(y), w, h);
  };
  function light(x,y,r,color) {
    const a = g.createRadialGradient(x,y,0,x,y,r);
    a.addColorStop(0,color);
    a.addColorStop(1,color.slice(0,7)+'00');
    dot(x-r,y-r,r*2,r*2,a);
  }
  g.save();
  g.scale(g.canvas.width/1672,g.canvas.height/941);
  for (let i=0;i<135;i++) {
    const x=rand()*1530, y=rand()*322;
    const f=Math.max(0,sin(t*(1+i%3)+i*3));
    g.globalAlpha=f*f;
    dot(x,y,2,2,'#fff6db');
    if (i%6===0) {
      dot(x-4,y,10,1,'#ffe5af');
      dot(x,y-4,1,10,'#ffffea');
      light(x,y,13,'#eddafe88');
    }
  }
  const m=(t+1)%5;
  if(m<1.6) for(let j=0;j<65;j++){
    g.globalAlpha=sin(m*Math.PI/1.6)*(1-j/65);
    dot(1230-m*336+j*2,28+m*158-j,4,2,'#fff1cd');
  }
  g.globalAlpha=1;
  companions(g,t,camp,sprites,light,dot,rand,reaction);
  const heat=sin(12*t)+.55*sin(21*t)+.25*sin(33*t);
  if(camp){
    light(765,730,230+heat*26,'#ff892055');
    for(let i=0;i<26;i++){
      const base=750+6*sin(i*.9)+3*sin(i+t*5);
      const u=i/25, h=(32+90*sin(u*Math.PI))*(.76+.25*sin(t*8+u*14)+.14*sin(12*t+i));
      for(let j=0;j<h;j+=5){
        g.globalAlpha=Math.min(.78,.1+j/45);
        dot(699+i*5+sin(t*7+j/22+u)*j*.17,base-j,7,6,
          j/h<.4?'#fffdda':j/h<.75?'#ffde49':'#ff962c');
      }
    }
    g.globalAlpha=1;
  } else {
    light(1036,713,111+heat*14,'#ffab286e');
    for(const [a,b] of [[1622,181],[1656,233]]) light(a,b,60+heat*5,'#ff9a2c65');
  }
  for(let i=0;i<(camp?84:42);i++){
    const a=(t*(1+i%3)/9+rand())%1;
    const px=camp?760+(rand()-.5)*108+sin(9*a+i)*24+a*37:rand()*1672;
    const py=camp?720-340*a:945-355*a;
    g.globalAlpha=sin(a*Math.PI);
    light(px,py,9,'#ff871189');
    dot(px,py,3,camp?5:3,'#ffe598');
  }
  g.restore();
}


const motion = document.querySelector('#motion');
if(motion){
  const reduce=matchMedia('(prefers-reduced-motion: reduce)');
  const active=new Set(), ready=new Map();
  let paused=reduce.matches, frame, last=0, time=0;
  const hero=document.querySelector('.hero');
  const roof=hero?.querySelector('.sky');
  const reaction={lookX:0,lookY:0,elapsed:Infinity};
  let targetX=0,targetY=0,celebration=-Infinity;
  if(hero){
    const clamp=n=>Math.max(-1,Math.min(1,n));
    function watch(x,y){
      if(paused) return;
      const box=roof.getBoundingClientRect();
      if(!box.width || !box.height) return;
      targetX=clamp(((x-box.left)*1672/box.width-1264)/340);
      targetY=clamp(((y-box.top)*941/box.height-450)/285);
    }
    function rest(){targetX=targetY=0;}
    hero.addEventListener('pointermove',e=>watch(e.clientX,e.clientY));
    hero.addEventListener('pointerdown',e=>watch(e.clientX,e.clientY));
    hero.addEventListener('pointerleave',rest);
    hero.addEventListener('pointercancel',rest);
    hero.addEventListener('focusin',e=>{
      const box=e.target.getBoundingClientRect();
      watch(box.left+box.width/2,box.top+box.height/2);
    });
    hero.addEventListener('focusout',rest);
    document.querySelector('#install-cmd').addEventListener('install-copied',()=>{
      if(paused || document.hidden) return;
      celebration=performance.now();
      hero.setAttribute('data-cheering','');
    });
  }
  async function art(name){
    const image=new Image();
    image.src='assets/atlas/'+name+'.webp';
    await image.decode();
    return image;
  }
  const controls=[motion,document.querySelector('#motion-outro')].filter(Boolean);
  let atlas;
  async function prepare(el){
    const camp=el.classList.contains('camp');
    atlas ??= art('rig').catch(error=>{
      atlas=undefined;
      throw error;
    });
    const [bg,rig,nap]=await Promise.all([art(camp?'roof2bg':'roofbg'),atlas,camp?art('nap'):null]);
    const poster=el.previousElementSibling;
    bg.alt=poster.alt;
    bg.className=poster.className;
    // Swap only when all assets have decoded, retaining the poster on failure.
    if(paused || document.hidden || !paint(el,{rig,nap,camp})) return null;
    poster.replaceWith(bg);
    return {rig,nap,camp};
  }
  function paint(el,sprites){
    const w=Math.min(3840,Math.ceil(el.clientWidth*devicePixelRatio));
    if(!w) return false;
    if(el.width!==w){
      el.width=w;
      el.height=Math.round(w*9/16);
    }
    const g=el.getContext('2d');
    g.clearRect(0,0,el.width,el.height);
    nightSky(g,time,sprites.camp,sprites,sprites.camp?undefined:reaction);
    return true;
  }
  function tick(now){
    if(now-last>=32){
      const dt=Math.min(80,now-last)/1000;
      time+=dt;
      const follow=1-Math.exp(-dt*9);
      reaction.lookX+=(targetX-reaction.lookX)*follow;
      reaction.lookY+=(targetY-reaction.lookY)*follow;
      reaction.elapsed=(now-celebration)/1000;
      if(reaction.elapsed>=1.65) hero.removeAttribute('data-cheering');
      last=now;
      for(const el of active) paint(el,ready.get(el));
    }
    frame=requestAnimationFrame(tick);
  }
  const visible=new Set();
  function sync(){
    cancelAnimationFrame(frame);
    document.body.classList.toggle('still',paused);
    for(const control of controls) control.textContent=paused?motion.dataset.start:motion.dataset.stop;
    active.clear();
    if(!visible.has(roof) || paused || document.hidden){
      celebration=-Infinity;
      hero?.removeAttribute('data-cheering');
      if(paused || document.hidden) return;
    }
    for(const el of visible){
      if(!ready.has(el)){
        ready.set(el,null);
        prepare(el).then(data=>{
          if(!data) return ready.delete(el);
          ready.set(el,data);
          sync();
        }).catch(()=>ready.delete(el));
      }else if(ready.get(el)) active.add(el);
    }
    if(active.size) frame=requestAnimationFrame(tick);
  }
  const observer=new IntersectionObserver(entries=>{
    for(const e of entries) e.isIntersecting?visible.add(e.target):visible.delete(e.target);
    sync();
  });
  const sizes=new ResizeObserver(entries=>{
    if(entries.some(e=>e.contentRect.width && visible.has(e.target) && !ready.has(e.target))) sync();
  });
  document.querySelectorAll('.sky').forEach(el=>{observer.observe(el);sizes.observe(el);});
  window.addEventListener('online',sync);
  for(const control of controls){
    control.hidden=false;
    control.onclick=()=>{paused=!paused;sync();};
  }
  reduce.onchange=()=>{paused=reduce.matches;sync();};
  document.addEventListener('visibilitychange',sync);
  sync();
}

// Lumen marks the current section along the lower edge of the sticky navigation.
const navigation=document.querySelector('.topbar nav');
if(navigation){
  const marker=document.createElement('span');
  marker.className='lumen-guide';
  marker.setAttribute('aria-hidden','true');
  navigation.append(marker);
  const links=[...navigation.querySelectorAll('a[href^="#"]')];
  const sections=links.map(link=>document.querySelector(link.hash));
  const heroScene=document.querySelector('.hero');
  const campScene=document.querySelector('.outro');
  let hovered,focused,current,queued;
  function locate(){
    queued=false;
    const bar=navigation.getBoundingClientRect();
    const heroBox=heroScene.getBoundingClientRect();
    const atRoof=heroBox.bottom>bar.bottom+heroBox.height*.42;
    let nearest=0,top=-Infinity;
    sections.forEach((section,i)=>{
      const y=section.getBoundingClientRect().top;
      if(y<=bar.bottom+innerHeight*.24 && y>top){nearest=i;top=y;}
    });
    const link=links[nearest];
    if(current!==link){
      current?.removeAttribute('aria-current');
      current=link;
      link.setAttribute('aria-current','location');
    }
    const target=hovered || (focused?.matches(':focus-visible') && focused) || (link.offsetWidth?link:links[0]);
    const box=target.getBoundingClientRect();
    marker.style.left=(box.left+box.width/2-bar.left)+'px';
    marker.classList.toggle('flying',!atRoof && campScene.getBoundingClientRect().top>innerHeight*.55);
  }
  function queue(){
    if(!queued){queued=true;requestAnimationFrame(locate);}
  }
  navigation.addEventListener('pointerover',e=>{if(e.pointerType!=='touch') hovered=e.target.closest('a');queue();});
  navigation.addEventListener('pointerleave',()=>{hovered=null;queue();});
  navigation.addEventListener('focusin',e=>{focused=e.target.closest('a');queue();});
  navigation.addEventListener('focusout',()=>{focused=null;queue();});
  addEventListener('scroll',queue,{passive:true});
  addEventListener('resize',queue);
  locate();
}
