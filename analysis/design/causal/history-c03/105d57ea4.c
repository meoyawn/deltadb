// Generated c pseudocode; not original source.
// Address: 0x105d57ea4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion8contains(unsigned long *a0,unsigned long *a1)
{
  unsigned long *v1; // x8 | x9
  long v2; // x28
  unsigned char v3; // w24
  unsigned long *v4; // x0 | x9
  int v5; // w0 | w8
  unsigned int v6; // w8
  unsigned long v7; // x2 | x8
  unsigned long v8; // x21
  unsigned long v9; // x10 | x2 | x22 | x8
  long v10; // x23 | x28
  
  v9 = a0[1];
  v4 = (unsigned long *)*a0;
  if ((unsigned long)a0[4] <= 1) {
    v9 = a0[4];
    v4 = a0;
  }
  if (v9) {
    v8 = *a1;
    if (v9 != 1) { // branch-flip
      v10 = 0;
      v3 = *(unsigned char *)&a1[1];
      do {
        v2 = (v9 >> 1) + v10;
        v1 = &v4[v2 * 4];
        v7 = *v1;
        v6 = v8 < v7;
        if (v7 < v8)
          v6 = 0xffffffff;
        if (v7 == v8) {
          v6 = (unsigned int)*(unsigned char *)&v1[1] - (unsigned int)v3;
          if (!v6) {
            v7 = 0x10;
            if (!*(unsigned char *)&v1[1])
              v7 = 0x14;
            v5 = memcmp((void *)((long)v1 + 9),(void *)((long)a1 + 9),v7);
            v6 = 0 < v5;
            if (v5 <= -1)
              v6 = 0xffffffff;
          }
        }
        if ((v6 & 0xff) != 1)
          v10 = v2;
        v9 -= v9 >> 1;
      } while (2 <= v9);
    }
    else {
      v10 = 0;
    }
    v1 = &v4[v10 * 4];
    if ((*v1 == v8) && (*(char *)&v1[1] == *(char *)&a1[1])) {
      v9 = 0x10;
      if (!*(char *)&v1[1])
        v9 = 0x14;
      return memcmp((void *)((long)v1 + 9),(void *)((long)a1 + 9),v9) == 0;
    }
  }
  return 0;
}
