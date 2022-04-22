mod bitknit {
struct BitknitLiteral {
  lookup: [u16; 516],
  a: [u16;301],
  freq: [u16;300],
  adapt_interval: u32,
}

struct BitknitDistanceLsb {
  lookup: [u16;64 + 4],
  a: [u16;40 + 1],
  freq: [u16;40],
  adapt_interval: u32,
}

struct BitknitDistanceBits {
  lookup: [u16;64 + 4],
  a: [u16;21 + 1],
  freq: [u16;21],
  adapt_interval: u32
}


struct BitknitState {
  recent_dist: [u32;8],
  last_match_dist: u32,
  recent_dist_mask: u32,
  bits: u32,
  bits2: u32,

  literals: [BitknitLiteral; 4],
  distance_lsb: [BitknitDistanceLsb; 4],
  distance_bits: BitknitDistanceBits,
}

fn BitknitLiteral_Init(model: &BitknitLiteral) {
  let i: usize = 0;
  let p: &u16;
  let p_end: &u16;

  for i in 0..=263 {
    model.a[i] = (0x8000 - 300 + 264) * i / 264;
  }
  for i in i..=300 {
    model.a[i] = (0x8000 - 300) + i;
}

  model.adapt_interval = 1024;
  for i in 0..=300{
    model.freq[i] = 1;
}

  let p = model.lookup;
  for i in 0..300 {
    p_end = &model.lookup[(model.a[i + 1] - 1) >> 6];
    
    loop {
      p[0] = p[1] = p[2] = p[3] = i;
      p += 4;
      if (p > p_end) {
        break;
      }
    }
    p = p_end + 1;
  }
}

fn BitknitDistanceLsb_Init(model: &BitknitDistanceLsb) {
  let i: usize;
  let p: &u16;
  let p_end: &u16;

  for i in 0..=40{
    model.a[i] = 0x8000 * i / 40;
}
  model.adapt_interval = 1024;
  for i in 0..=40{
    model.freq[i] = 1;
  }

  let p = model.lookup;
  for i in 0..=40 {
    p_end = &model.lookup[(model.a[i + 1] - 1) >> 9];
    loop {
      p[0] = p[1] = p[2] = p[3] = i;
      p += 4;
      if(p > p_end) {
        break;
      }
    }
    p = p_end + 1;
  }
}

fn BitknitDistanceBits_Init(model: &BitknitDistanceBits) {
  let i: usize;
  let p: &u16;
  let p_end: &u16;

  for i in i..=21{
    model.a[i] = 0x8000 * i / 21;
}

  model.adapt_interval = 1024;

  for i in 0..21{
    model.freq[i] = 1;
  }

  let p = model.lookup;

  for i in 0..=21 {
    p_end = &model.lookup[(model.a[i + 1] - 1) >> 9];
    loop {
      p[0] = p[1] = p[2] = p[3] = i;
      p += 4;
      if(p > p_end) {break;}
    }
    p = p_end + 1;
  }
}

fn BitknitState_Init(bk: &BitknitState) {
  let i: usize;

  bk.last_match_dist = 1;
  for i in 0..8{
    bk.recent_dist[i] = 1;}

  bk.recent_dist_mask =
      (7 << (7 * 3)) | (6 << (6 * 3)) |
      (5 << (5 * 3)) | (4 << (4 * 3)) |
      (3 << (3 * 3)) | (2 << (2 * 3)) |
      (1 << (1 * 3)) | (0 << (0 * 3));

  for i in 0..4{
    BitknitLiteral_Init(&bk.literals[i]);
  }
  for i in 0..4{
      BitknitDistanceLsb_Init(&bk.distance_lsb[i]);
  }
  
  BitknitDistanceBits_Init(&bk.distance_bits);
}

fn BitknitLiteral_Adaptive(model: &BitknitLiteral, sym: u32) {
  let i: usize;
  let sum: u32;
  let p: &u16;
  let p_end: &u16;

  model.adapt_interval = 1024;
  model.freq[sym] += 725;

  sum = 0;
  for i in 0..300 {
    sum += model.freq[i];
    model.freq[i] = 1;
    model.a[i + 1] = model.a[i + 1] + ((sum - model.a[i + 1]) >> 1);
  }

  let p = mode.lookup;
  for i in 0..300 {
    p_end = &model.lookup[(model.a[i + 1] - 1) >> 6];
    loop {
      p[0] = p[1] = p[2] = p[3] = i;
      p += 4;
      if(p > p_end) {break;}
    }
    
    p = p_end + 1;
  }
}

fn BitknitLiteral_Lookup(model: &BitknitLiteral, bits: &u32) -> u32 {
  let masked: u32 = &bits & 0x7FFF;
  let sym: usize = model.lookup[masked >> 6];
  sym += masked > model.a[sym + 1];
  
  while masked >= model.a[sym + 1] {
    sym += 1;
  }

  bits = masked + (*bits >> 15) * (model.a[sym + 1] - model.a[sym]) - model.a[sym];
  model.freq[sym] += 31;
  if (--model.adapt_interval == 0) {
    BitknitLiteral_Adaptive(model, sym);
  }
  return sym;
}

fn BitknitDistanceLsb_Adaptive(model: &BitknitDistanceLsb, sym: u32) {
  let i: usize;
  let sum: u32 ;
  let p: &u16; 
  let p_end: &u16 ;

  model.adapt_interval = 1024;
  model.freq[sym] += 985;

  sum = 0;
  for i in 0..40 {
    sum += model.freq[i];
    model.freq[i] = 1;
    model.a[i + 1] = model.a[i + 1] + ((sum - model.a[i + 1]) >> 1);
  }

  let p = model.lookup;
  for i in 0..40 {
    p_end = &model.lookup[(model.a[i + 1] - 1) >> 9];
    loop {
      p[0] = p[1] = p[2] = p[3] = i;
      p += 4;
      if(!(p <= p_end)) {break;}
    } 
    p = p_end + 1;
  }
}

fn BitknitDistanceLsb_Lookup(model: &BitknitDistanceLsb, bits: &u32) -> u32 {
  let masked: u32  = *bits & 0x7FFF;
  let sym: usize  = model.lookup[masked >> 9];
  sym += masked > model.a[sym + 1];
  loop {
    sym += 1;
    if(!(masked >= model.a[sym + 1])) {break;}
  }
    
  *bits = masked + (*bits >> 15) * (model.a[sym + 1] - model.a[sym]) - model.a[sym];
  model.freq[sym] += 31;
  if (--model.adapt_interval == 0){
    BitknitDistanceLsb_Adaptive(model, sym);
  }
  return sym;
}


fn BitknitDistanceBits_Adaptive(model: &BitknitDistanceBits, sym:u32 ) {
  let i: usize;
  let sum: u32 ;
  let p: &u16;
  let p_end: &u16;

  model.adapt_interval = 1024;
  model.freq[sym] += 1004;

  sum = 0;
  for i in 0..21 {
    sum += model.freq[i];
    model.freq[i] = 1;
    model.a[i + 1] = model.a[i + 1] + ((sum - model.a[i + 1]) >> 1);
  }
  let p = model.lookup;
  for i in 0..21 {
    p_end = &model.lookup[(model.a[i + 1] - 1) >> 9];
    loop {
      p[0] = p[1] = p[2] = p[3] = i;
      p += 4;
      if(p<=p_end) {
        break;
      }
    }
    p = p_end + 1;
  }
}

fn BitknitDistanceBits_Lookup(model: &BitknitDistanceBits, bits: &u32) -> u32 {
  let masked: u32 = *bits & 0x7FFF;
  let sym: usize = model.lookup[masked >> 9];
  sym += masked > model.a[sym + 1];
  
  while (masked >= model.a[sym + 1]){
    sym += 1;}
  *bits = masked + (*bits >> 15) * (model.a[sym + 1] - model.a[sym]) - model.a[sym];
  model.freq[sym] += 31;
  if (--model.adapt_interval == 0){
    BitknitDistanceBits_Adaptive(model, sym);}
  return sym;
}

fn BitknitCopyLongDist(dst: &u8, dist: usize, length: usize) {
  const src: &u8 = dst - dist;
  dst[0] = src[0];
  dst[1] = src[1];
  if (length > 16) {
    loop {
      dst[2] = src[2];
      dst += 8;
      src += 8;
      length -= 8;
      if(length > 16) {
        break
      }
    }
  }
}

fn BitknitCopyShortDist(dst: u8, dist: usize, length: usize) {
  const src: &u8 = dst - dist;
  if (dist >= 4) {
    dst[0] = src[0];
    dst[1] = src[1];
    dst[2] = src[2];
    if (length > 12) {
      dst[3] = src[3];
      if (length > 16) {
        loop {
          dst[4] = src[4];
          length -= 4;
          dst += 4;
          src += 4;
          if(length > 16) {
            break;
          }
        }
      }
    }
  } else if (dist == 1) {
    memset(dst, *src, length);
  } else {
    dst[0] = src[0];
    dst[1] = src[1];
    dst[2] = src[2];
    dst[3] = src[3];
    dst[4] = src[4];
    dst[5] = src[5];
    dst[6] = src[6];
    dst[7] = src[7];
    dst[8] = src[8];
    while (length > 9) {
      dst[9] = src[9];
      dst += 1;
      src += 1;
      length -= 1;
    }
  }
}

fn RENORMALIZE(bits: u32, bits2: u32, bitst: u32, src: u8) {
  if bits < 0x100000 {
    bits = (bits << 16) | src;
    src += 2;
  }
  bitst = bits;
  bits = bits2;
  bits2 = bitst;
}

fn Bitknit_Decode(src: &u8, src_end: &u8, dst: &u8, dst_end: &u8, dst_start: &u8, bk: &BitknitState) -> usize{
  const src_in: &u8 = src;
  BitknitLiteral *litmodel[4];
  BitknitDistanceLsb *distancelsb[4];
  let i: usize;
  let last_match_negative: i32;
  let bits: u32;
  let bits2: u32;
  let bitst: u32;
  let v: u32;
  let a: u32;
  let n: u32;
  let copy_length: u32;
  let recent_dist_mask: u32;
  let match_dist: u32;

  for i in 0..4 {
    litmodel[i] = &bk.literals[(i - dst_start) & 3];
}
for i in 0..4 {
    distancelsb[i] = &bk.distance_lsb[(i - dst_start) & 3];
}

  recent_dist_mask = bk.recent_dist_mask;
  bits = 0x10000;
  bits2 = 0x10000;
  last_match_negative = - bk.last_match_dist;

  v = &src;
  src += 4;
  
  if (v < 0x10000){
    return 0;
  }

  a = v >> 4;
  n = v & 0xF;
  if (a < 0x10000){
    a = (a << 16) | &src;
     src += 2;
    }
  bits = a >> n;
  if (bits < 0x10000){
    bits = (bits << 16) | &src;
     src += 2;
    }
  a = (a << 16) | &src; 
  src += 2;
  
  bits2 = (1 << (n + 16)) | (a & ((1 << (n + 16)) - 1));
  
  if (dst == dst_start) {
    *dst++ = bits;
    bits >>= 8;
    RENORMALIZE();
  }
  
  while (dst + 4 < dst_end) {
    uint32 sym = BitknitLiteral_Lookup(litmodel[(intptr_t)dst & 3], &bits);
    RENORMALIZE();

    if (sym < 256) {
      *dst++ = sym + dst[last_match_negative];

      if (dst + 4 >= dst_end)
        break;

      sym = BitknitLiteral_Lookup(litmodel[(intptr_t)dst & 3], &bits);
      RENORMALIZE();

      if (sym < 256) {
        *dst++ = sym + dst[last_match_negative];
        continue;
      }
    }

    if (sym >= 288) {
      uint32 nb = sym - 287;
      sym = (bits & ((1 << nb) - 1)) + (1 << nb) + 286;
      bits >>= nb;
      RENORMALIZE();
    }

    copy_length = sym - 254;

    sym = BitknitDistanceLsb_Lookup(distancelsb[(intptr_t)dst & 3], &bits);
    RENORMALIZE();

    if (sym >= 8) {
      uint32 nb = BitknitDistanceBits_Lookup(&bk.distance_bits, &bits);
      RENORMALIZE();

      match_dist = bits & ((1 << (nb & 0xF)) - 1);
      bits >>= (nb & 0xF);
      RENORMALIZE();
      if (nb >= 0x10)
        match_dist = (match_dist << 16) | *(uint16*)src, src += 2;
      match_dist = (32 << nb) + (match_dist << 5) + sym - 39;

      bk.recent_dist[(recent_dist_mask >> 21) & 7] = bk.recent_dist[(recent_dist_mask >> 18) & 7];
      bk.recent_dist[(recent_dist_mask >> 18) & 7] = match_dist;

    } else {
      size_t idx = (recent_dist_mask >> (3 * sym)) & 7;
      uint32 mask = ~7 << (3 * sym);
      match_dist = bk.recent_dist[idx];
      recent_dist_mask = (recent_dist_mask & mask) | (idx + 8 * recent_dist_mask) & ~mask;
    }
    
    if (match_dist >= 8) {
      BitknitCopyLongDist(dst, match_dist, copy_length);
    } else {
      BitknitCopyShortDist(dst, match_dist, copy_length);
    }

    dst += copy_length;

    last_match_negative = -(intptr_t)match_dist;
  }
  *(uint32*)dst = (uint16)bits | bits2 << 16;

  bk.last_match_dist = -last_match_negative;
  bk.recent_dist_mask = recent_dist_mask;
  return src - src_in;
}
}