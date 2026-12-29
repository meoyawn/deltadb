// Generated c pseudocode; not original source.
// Address: 0x105657b6c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intyRShECselsIFnXOfRf_12delta_remote(char *a0,long *a1)
{
  unsigned short v1; // w8
  unsigned int v2; // w10
  unsigned long v3; // tmp
  unsigned char *v4; // x11 | x8
  unsigned long v5; // x9
  unsigned char v6; // w10
  unsigned long v7; // x10
  unsigned char v8; // w10 | w11
  long v9; // x12
  
  v5 = a1[1];
  if (!v5) {
    *a0 = 0;
    *(unsigned long *)&a0[8] = 0x1098d04b0;
    return;
  }
  v4 = (unsigned char *)*a1;
  v9 = v5 - 1;
  v6 = *v4;
  v7 = (char)v6;
  *a1 = (long)&v4[1];
  a1[1] = v9;
  if (0 <= (long)v7) goto label_105657b8c;
  if (v6 <= 0x8f) {
    v6 &= 0xf;
    v8 = 0x80;
label_105657bc4:
    *a0 = 2;
    a0[1] = v8;
    a0[2] = v6;
    return;
  }
  if (v6 <= 0x9f) {
    *a0 = 2;
    a0[1] = 0x90;
    a0[2] = v6 & 0xf;
    return;
  }
  if (v6 <= 0xbf) {
    *a0 = 2;
    a0[1] = 0xa0;
    a0[2] = v6 & 0x1f;
    return;
  }
  v8 = v6;
  if (0xe0 <= v6)
    v8 = 0xe0;
  if (0xd0 <= v8) { // branch-flip
    if (0xd2 <= v8) { // branch-flip
      if (v8 != 0xd2) { // branch-flip
        if (v8 != 0xd3) {
          if (v8 != 0xe0) goto label_105657bc4;
label_105657c54:
          *a0 = 3;
          return;
        }
        if (9 <= v5) {
          v7 = (*(unsigned long *)&v4[1] & 0xff00ff00ff00ff00) >> 8 | (*(unsigned long *)&v4[1] & 0xff00ff00ff00ff) << 8;
          v3 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
          v7 = v3 >> 0x20 | v3 << 0x20;
          *a1 = (long)&v4[9];
          a1[1] = v5 - 9;
          if (!((v3 & 0xffffffff) >> 0x1f)) goto label_105657b8c;
          goto label_105657c54;
        }
      }
      else if (5 <= v5) {
        v2 = (*(unsigned int *)&v4[1] & 0xff00ff00) >> 8 | (*(unsigned int *)&v4[1] & 0xff00ff) << 8;
        v2 = v2 >> 0x10 | v2 << 0x10;
        v7 = v2;
        *a1 = (long)&v4[5];
        a1[1] = v5 - 5;
        if (0 <= (int)v2) {
label_105657b8c:
          *(unsigned long *)&a0[8] = v7;
          *a0 = 0xff;
          return;
        }
        goto label_105657c54;
      }
    }
    else {
      if (v8 == 0xd0) {
        if (!v9) goto label_105657db4;
        v7 = (char)v4[1];
        *a1 = (long)&v4[2];
        a1[1] = v5 - 2;
        if (0 <= (long)v7) goto label_105657b8c;
        goto label_105657c54;
      }
      if (v8 != 0xd1) goto label_105657bc4;
      if (3 <= v5) {
        v2 = (unsigned int)(*(unsigned short *)&v4[1] >> 8) | (*(unsigned short *)&v4[1] & 0xff00ff) << 8;
        *a1 = (long)&v4[3];
        a1[1] = v5 - 3;
        if (0 <= (int)(v2 << 0x10)) {
          *(unsigned long *)&a0[8] = v2;
          *a0 = 0xff;
          return;
        }
        goto label_105657c54;
      }
    }
  }
  else if (0xce <= v8) { // branch-flip
    if (v8 != 0xce) { // branch-flip
      if (v8 != 0xcf) goto label_105657bc4;
      if (9 <= v5) {
        v7 = (*(unsigned long *)&v4[1] & 0xff00ff00ff00ff00) >> 8 | (*(unsigned long *)&v4[1] & 0xff00ff00ff00ff) << 8;
        v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
        *a1 = (long)&v4[9];
        a1[1] = v5 - 9;
        *(unsigned long *)&a0[8] = v7 >> 0x20 | v7 << 0x20;
        *a0 = 0xff;
        return;
      }
    }
    else if (5 <= v5) {
      v2 = (*(unsigned int *)&v4[1] & 0xff00ff00) >> 8 | (*(unsigned int *)&v4[1] & 0xff00ff) << 8;
      *a1 = (long)&v4[5];
      a1[1] = v5 - 5;
      *(unsigned long *)&a0[8] = (unsigned long)(v2 >> 0x10 | v2 << 0x10);
      *a0 = 0xff;
      return;
    }
  }
  else {
    if (v8 == 0xcc) {
      if (v9) {
        v6 = v4[1];
        *a1 = (long)&v4[2];
        a1[1] = v5 - 2;
        *(unsigned long *)&a0[8] = v6;
        *a0 = 0xff;
        return;
      }
      goto label_105657db4;
    }
    if (v8 != 0xcd) goto label_105657bc4;
    if (3 <= v5) {
      v1 = *(unsigned short *)&v4[1];
      *a1 = (long)&v4[3];
      a1[1] = v5 - 3;
      *(unsigned long *)&a0[8] = (unsigned long)((unsigned int)(v1 >> 8) | (v1 & 0xff00ff) << 8);
      *a0 = 0xff;
      return;
    }
  }
  *a1 = (long)&v4[v5];
label_105657db4:
  a1[1] = 0;
  *a0 = 1;
  *(unsigned long *)&a0[8] = 0x1098d04b0;
  return;
}
