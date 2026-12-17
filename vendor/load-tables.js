{
  const data = globalThis.duckTables;
  let offset = 0;
  function take(n) {
    offset += n;
    return data.subarray(offset - n, offset);
  }
  function rows(n, width) {
    return Array.from({length:n}, () => take(width));
  }
  for (let i=0; i<sb.length; i++) bc[sb[i]] = i;
  Qa=take(15582);
  Xa=rows(15582, 36);
  Za=take(48);
  ub=take(15582);
  gb=rows(48, 24);
  eb=take(48);
  cb=rows(48, 36);
  jb=rows(48, 48);
  rb=rows(6435, 28);
  fb=take(450450);
  Bb=rows(6435, 16);
  kb=rows(70, 28);
  vb=rows(70, 16);
  wb=rows(29400, 20);
  hb=take(29400);
  pb=take(1937880);
  Qb=rows(168, 12);
  Rb=rows(168, 12);
  dc=take(11880);
  Pb=take(1538);
  cc=take(1538);
  Xb=take(1538);
  if (offset !== data.length) throw Error('Invalid 4x4 data');
  delete globalThis.duckTables;
}
