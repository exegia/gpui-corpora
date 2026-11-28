function A(t){let e=t.replace("#","");e.length===3&&(e=e.split("").map(r=>r+r).join(""));const o=parseInt(e,16);return{r:o>>16&255,g:o>>8&255,b:o&255}}function x(t,e,o){const r=s=>Math.max(0,Math.min(255,Math.round(s))).toString(16).padStart(2,"0");return`#${r(t)}${r(e)}${r(o)}`}function S(t,e,o){t/=255,e/=255,o/=255;const r=Math.max(t,e,o),s=Math.min(t,e,o);let n,l,c=(r+s)/2;if(r===s)n=l=0;else{const i=r-s;switch(l=c>.5?i/(2-r-s):i/(r+s),r){case t:n=(e-o)/i+(e<o?6:0);break;case e:n=(o-t)/i+2;break;case o:n=(t-e)/i+4;break}n/=6}return{h:n*360,s:l,l:c}}function y(t,e,o){t/=360;let r,s,n;if(e===0)r=s=n=o;else{const l=(a,u,f)=>(f<0&&(f+=1),f>1&&(f-=1),f<.16666666666666666?a+(u-a)*6*f:f<.5?u:f<.6666666666666666?a+(u-a)*(.6666666666666666-f)*6:a),c=o<.5?o*(1+e):o+e-o*e,i=2*o-c;r=l(i,c,t+1/3),s=l(i,c,t),n=l(i,c,t-1/3)}return{r:r*255,g:s*255,b:n*255}}function b(t){const e=A(t||"#2563EB"),{h:o,s:r,l:s}=S(e.r,e.g,e.b),n=Math.min(.96,s+(1-s)*.65),l=Math.max(.15,r*.75),c=y(o,l,n),i=Math.max(.25,Math.min(.85,s*1.02)),a=y(o,r,i),u=Math.max(.1,s*.45),f=Math.min(1,r*1.25),h=y(o,f,u);return{gradient:[x(c.r,c.g,c.b),x(a.r,a.g,a.b),x(h.r,h.g,h.b)]}}function G(t){let e=5381;const o=String(t||"");for(let r=0;r<o.length;r++)e=(e<<5)+e+o.charCodeAt(r)|0;return(e>>>0).toString(36)}function O(t="glass",e=""){return`${t}_${G(e)}`}function I(t){const e=String(t).trim();return/<(path|circle|ellipse|rect|line|polyline|polygon|g)\b/i.test(e)?e.replace(/<[a-zA-Z][^<>]*\/?>/g,o=>{const r=(/^<([a-zA-Z][a-zA-Z0-9]*)/.exec(o)||[])[1]||"",s=/^(path|circle|ellipse|rect|line|polyline|polygon)$/i.test(r);let n=o.replace(/stroke\s*=\s*(['"])[^'"]*\1/gi,'stroke="white"').replace(/(fill|stroke)-opacity\s*=\s*(['"])[^'"]*\2/gi,'$1-opacity="1"').replace(/fill\s*=\s*(['"])([^'"]*)\1/gi,(l,c,i)=>/^none$/i.test(i.trim())?l:'fill="white"');return s&&/stroke(\s|=|\/|>)/i.test(n)&&!/fill\s*=/i.test(n)&&(n=n.replace(/^<([a-zA-Z][a-zA-Z0-9]*)/,'<$1 fill="none"')),n}):`<path d="${e}" fill="white"/>`}function C(t,e={}){if(!t)return"";const o=I(t);let r;e.color?r=b(e.color):e.colors&&Array.isArray(e.colors)?r={gradient:e.colors,shadow:e.shadow||"rgba(50, 46, 75, 0.55)"}:r=b("#64748B");const s=e.id||O("glass",t+(e.color||"")+(e.size||"")),n=e.size||240,l=r.gradient;return`<svg width="${n}" height="${n}" viewBox="0 0 240 240" fill="none" xmlns="http://www.w3.org/2000/svg" class="glass-icon-glyph">
  <mask id="glyph_${s}" maskUnits="userSpaceOnUse" x="0" y="0" width="240" height="240" style="mask-type: alpha;">
    <g transform="translate(24 24) scale(8)">
      <g fill="white" color="white">
        <g>${o}</g>
      </g>
    </g>
  </mask>
  <g mask="url(#glyph_${s})">
    <g filter="url(#engrave_${s})">
      <g mask="url(#glyph_${s})">
        <rect x="0" y="0" width="240" height="240" fill="url(#ink_${s})"></rect>
      </g>
    </g>
  </g>
  <defs>
    <filter id="engrave_${s}" x="-50%" y="-50%" width="200%" height="200%" filterUnits="userSpaceOnUse" color-interpolation-filters="sRGB">
      <feFlood flood-opacity="0" result="bg"></feFlood>
      <feColorMatrix in="SourceAlpha" type="matrix" values="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 127 0"></feColorMatrix>
      <feMorphology radius="24.2857" operator="erode" in="SourceAlpha"></feMorphology>
      <feOffset dx="14.5714" dy="17"></feOffset>
      <feGaussianBlur stdDeviation="9.71429"></feGaussianBlur>
      <feColorMatrix type="matrix" values="0 0 0 0 0.270757 0 0 0 0 0.230207 0 0 0 0 0.53433 0 0 0 0.35 0"></feColorMatrix>
      <feBlend mode="multiply" in2="bg" result="d1"></feBlend>
      <feColorMatrix in="SourceAlpha" type="matrix" values="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 127 0"></feColorMatrix>
      <feMorphology radius="24.2857" operator="erode" in="SourceAlpha"></feMorphology>
      <feOffset dx="4.85714" dy="4.85714"></feOffset>
      <feGaussianBlur stdDeviation="2.42857"></feGaussianBlur>
      <feColorMatrix type="matrix" values="0 0 0 0 0.0469801 0 0 0 0 0 0 0 0 0 0.352351 0 0 0 0.25 0"></feColorMatrix>
      <feBlend mode="multiply" in2="d1" result="d2"></feBlend>
      <feBlend mode="normal" in="SourceGraphic" in2="d2" result="shape"></feBlend>
      <feColorMatrix in="SourceAlpha" type="matrix" values="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0" result="softTL"></feColorMatrix>
      <feOffset dx="-2.42857" dy="-2.42857"></feOffset>
      <feGaussianBlur stdDeviation="1.21429"></feGaussianBlur>
      <feComposite in2="softTL" operator="arithmetic" k2="-1" k3="1"></feComposite>
      <feColorMatrix type="matrix" values="0 0 0 0 0.130195 0 0 0 0 0.188321 0 0 0 0 0.420823 0 0 0 0.3 0"></feColorMatrix>
      <feBlend mode="normal" in2="shape" result="i1"></feBlend>
      <feColorMatrix in="SourceAlpha" type="matrix" values="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0" result="softBR"></feColorMatrix>
      <feOffset dx="2.42857" dy="2.42857"></feOffset>
      <feGaussianBlur stdDeviation="1.21429"></feGaussianBlur>
      <feComposite in2="softBR" operator="arithmetic" k2="-1" k3="1"></feComposite>
      <feColorMatrix type="matrix" values="0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 0 0 0 0.9 0"></feColorMatrix>
      <feBlend mode="normal" in2="i1" result="i2"></feBlend>
    </filter>

    <radialGradient id="ink_${s}" cx="0" cy="0" r="1" gradientUnits="userSpaceOnUse" gradientTransform="translate(120 80) rotate(70) scale(180 360)">
      <stop stop-color="${l[0]}"></stop>
      <stop offset="0.5" stop-color="${l[1]}"></stop>
      <stop offset="1" stop-color="${l[2]}"></stop>
    </radialGradient>
  </defs>
</svg>`}
export { C as convert };
