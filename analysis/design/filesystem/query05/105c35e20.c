// Generated c pseudocode; not original source.
// Address: 0x105c35e20; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
undefined16 __RNCNvNtCs3D23YHuNlAj_7deltadb8worktree18order_disk_changess1_0B5_(long *a0,unsigned long *a1)
{
  unsigned long v1; // x0 | x22 | x23
  unsigned long v2; // x0 | x21 | x22 | x3
  char v3 [16]; // x1:x0
  unsigned long v4; // x1 | x20 | x21
  unsigned long v5; // x0 | x1 | x21 | x23 | x24 | x26 | x8
  long v6; // d0 | x23 | x24 | x8 | x9
  long *v7; // x21 | x22 | x23 | x26 | x27
  long *v8; // x22 | x23 | x25
  long *v9; // x22 | x23 | x26 | x27
  unsigned long v10; // x25 | x27 | x28
  long v11; // d0 | x1 | x20 | x28 | x8 | x9
  
  v6 = *a1 - 2;
  if (*a1 <= 1)
    v6 = 4;
  if (3 <= v6) { // branch-flip
    if (5 <= v6) { // branch-flip
      if (v6 != 5) { // branch-flip
        v5 = a1[0xb];
        v4 = a1[0xc];
        v5 = ~__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(v5 + 0x10,v4);
        v2 = 9;
      }
      else {
        v5 = a1[0x11];
        v4 = a1[0x12];
        v5 = ~__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(v5 + 0x10,v4);
        v2 = 8;
      }
    }
    else if (v6 != 3) { // branch-flip
      v6 = ((long *)*a0)[3];
      if (v6) {
        v8 = *(long **)(long *)*a0;
        v11 = *v8;
        v5 = a1[6];
        v4 = a1[7];
        v10 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080;
        v7 = &v8[1];
        do {
          while (!v10) {
            v9 = &v7[1];
            v11 = *v7;
            v8 = &v8[-0x10];
            v10 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080;
            v7 = v9;
          }
          v1 = (v10 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v10 >> 7 & 0xff00ff00ff00ff) << 8;
          v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
          v1 = LZCOUNT(v1 >> 0x20 | v1 << 0x20) & 0x78;
          v11 = *(long *)((long)v8 + v1 * -2 + -0x10);
          v2 = *(unsigned long *)((long)v8 + v1 * -2 + -8);
          if (__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath11starts_with(v5 + 0x10,v4,v11 + 0x10,v2)) {
            v1 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(v5 + 0x10,v4);
            if ((unsigned long)__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(v11 + 0x10,v2) < v1) {
              v5 = a1[6];
              v4 = a1[7];
              v2 = 0; // return-dupe
              v5 = ~__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(v5 + 0x10,v4);
              *(unsigned long *)&v3[8] = v5; // return-dupe
              *(unsigned long *)v3 = v2;
              return *(unsigned __int128 *)v3;
            }
          }
          v10 = v10 - 1 & v10;
          v6 -= 1;
        } while (v6);
      }
      if (((char *)a1)[0x21]) { // branch-flip
        v7 = *(long **)(long *)a0[2];
        v8 = &v7[1];
        v6 = *v7;
        v10 = CONCAT17(-(0 <= v6),CONCAT16(-('\0' <= (char)((unsigned long)v6 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v6 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v6 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v6 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v6 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v6 >> 8)),-('\0' <= (char)v6)))))))) & 0x8080808080808080;
        v6 = ((long *)a0[2])[3];
        v5 = a1[6];
        v4 = a1[7];
        do {
          if (!v6) {
            v5 = a1[0x1a];
            v4 = a1[0x1b];
            v5 = ~__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(v5 + 0x10,v4);
            v2 = 6;
            *(unsigned long *)&v3[8] = v5;
            *(unsigned long *)v3 = v2;
            return *(unsigned __int128 *)v3;
          }
          while (!v10) {
            v9 = &v8[1];
            v11 = *v8;
            v7 = &v7[-0x10];
            v10 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080;
            v8 = v9;
          }
          v1 = (v10 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v10 >> 7 & 0xff00ff00ff00ff) << 8;
          v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
          v10 = v10 - 1 & v10;
          v1 = LZCOUNT(v1 >> 0x20 | v1 << 0x20) & 0x78;
          v6 -= 1;
          v11 = *(long *)((long)v7 + v1 * -2 + -0x10);
          v2 = *(unsigned long *)((long)v7 + v1 * -2 + -8);
        } while (!(__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath11starts_with(v5 + 0x10,v4,v11 + 0x10,v2) & 1));
        v5 = a1[6];
        v4 = a1[7];
        v5 = ~__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(v5 + 0x10,v4);
        v2 = 3;
      }
      else {
        v5 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(a1[0x1a] + 0x10,a1[0x1b]);
        v2 = 1;
      }
    }
    else {
      v6 = ((long *)*a0)[3];
      v5 = a1[2];
      v4 = a1[3];
      if (v6) {
        v8 = *(long **)(long *)*a0;
        v11 = *v8;
        v10 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080;
        v7 = &v8[1];
        do {
          while (!v10) {
            v9 = &v7[1];
            v11 = *v7;
            v8 = &v8[-0x10];
            v10 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080;
            v7 = v9;
          }
          v1 = (v10 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v10 >> 7 & 0xff00ff00ff00ff) << 8;
          v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
          v1 = LZCOUNT(v1 >> 0x20 | v1 << 0x20) & 0x78;
          v11 = *(long *)((long)v8 + v1 * -2 + -0x10);
          v2 = *(unsigned long *)((long)v8 + v1 * -2 + -8);
          if (__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath11starts_with(v5 + 0x10,v4,v11 + 0x10,v2)) {
            v1 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(v5 + 0x10,v4);
            if ((unsigned long)__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(v11 + 0x10,v2) < v1) {
              v5 = a1[2];
              v4 = a1[3];
              v2 = 0;
              v5 = ~__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(v5 + 0x10,v4);
              *(unsigned long *)&v3[8] = v5;
              *(unsigned long *)v3 = v2;
              return *(unsigned __int128 *)v3;
            }
          }
          v10 = v10 - 1 & v10;
          v6 -= 1;
        } while (v6);
        v5 = a1[2];
        v4 = a1[3];
      }
      v5 = ~__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(v5 + 0x10,v4);
      v2 = 4;
    }
  }
  else if (v6) { // branch-flip
    v11 = 0x58;
    if (v6 != 1)
      v11 = 0x48;
    v6 = *(long *)((long)a1 + v11);
    v11 = ((long *)((long)a1 + v11))[1];
    v5 = ~__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(v6 + 0x10,v11);
    v2 = 7;
  }
  else {
    v5 = a1[6];
    v4 = a1[7];
    v7 = (long *)**(long **)a0[1];
    v8 = &v7[1];
    v6 = *v7;
    v10 = CONCAT17(-(0 <= v6),CONCAT16(-('\0' <= (char)((unsigned long)v6 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v6 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v6 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v6 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v6 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v6 >> 8)),-('\0' <= (char)v6)))))))) & 0x8080808080808080;
    v6 = (*(long **)a0[1])[3];
    do {
      if (!v6) {
        v5 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(a1[6] + 0x10,a1[7]);
        v2 = 2;
        *(unsigned long *)&v3[8] = v5;
        *(unsigned long *)v3 = v2;
        return *(unsigned __int128 *)v3;
      }
      while (!v10) {
        v9 = &v8[1];
        v11 = *v8;
        v7 = &v7[-0x10];
        v10 = CONCAT17(-(0 <= v11),CONCAT16(-('\0' <= (char)((unsigned long)v11 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v11 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v11 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v11 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v11 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v11 >> 8)),-('\0' <= (char)v11)))))))) & 0x8080808080808080;
        v8 = v9;
      }
      v1 = (v10 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v10 >> 7 & 0xff00ff00ff00ff) << 8;
      v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
      v10 = v10 - 1 & v10;
      v1 = LZCOUNT(v1 >> 0x20 | v1 << 0x20) & 0x78;
      v6 -= 1;
      v11 = *(long *)((long)v7 + v1 * -2 + -0x10);
      v2 = *(unsigned long *)((long)v7 + v1 * -2 + -8);
    } while (!(__RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath11starts_with(v5 + 0x10,v4,v11 + 0x10,v2) & 1));
    v5 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath3len(a1[6] + 0x10,a1[7]);
    v2 = 5;
  }
  *(unsigned long *)&v3[8] = v5;
  *(unsigned long *)v3 = v2;
  return *(unsigned __int128 *)v3;
}
