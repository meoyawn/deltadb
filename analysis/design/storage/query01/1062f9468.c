// Generated c pseudocode; not original source.
// Address: 0x1062f9468; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsh_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction15complete_commit(long *a0)
{
  unsigned long v1; // tmp
  unsigned long *v2; // x0
  long *v3; // x23 | x8
  long v4; // x19
  long v5; // x21 | x8
  long *v6; // x22 | x23
  long *v7; // x23
  unsigned long v8; // x20 | x24 | x8 | x9
  long v9; // d0 | tmp_ldxn | x8
  
  v4 = *a0;
  if (*(long *)(v4 + 0x40)) { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e4b0);
label_1062f9724:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e498);
  }
  else {
    *(unsigned long *)(v4 + 0x40) = 0xffffffffffffffff;
    v5 = *(long *)(v4 + 0x60);
    if (v5) { // branch-flip
      v6 = *(long **)(v4 + 0x48);
      v7 = &v6[1];
      v9 = *v6;
      v8 = CONCAT17(-(0 <= v9),CONCAT16(-('\0' <= (char)((unsigned long)v9 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v9 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v9 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v9 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v9 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v9 >> 8)),-('\0' <= (char)v9)))))))) & 0x8080808080808080;
      do {
        while (!v8) {
          v3 = &v7[1];
          v9 = *v7;
          v6 = &v6[-0x10];
          v8 = CONCAT17(-(0 <= v9),CONCAT16(-('\0' <= (char)((unsigned long)v9 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v9 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v9 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v9 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v9 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v9 >> 8)),-('\0' <= (char)v9)))))))) & 0x8080808080808080;
          v7 = v3;
        }
        v1 = (v8 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v8 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v2 = (unsigned long *)((long)v6 + (LZCOUNT(v1 >> 0x20 | v1 << 0x20) & 0x78U) * -2 + -0x10);
        v3 = (long *)*v2;
        v9 = *v3;
        *v3 = v9 + -1;
        LORelease();
        if (v9 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(v2);
        }
        v8 = v8 - 1 & v8;
        v5 -= 1;
      } while (v5);
      v8 = *(unsigned long *)(v4 + 0x50);
      if (v8) { // branch-flip
        _quirks_memset.memset(*(unsigned long *)(v4 + 0x48),0xff,v8 + 9);
        if (8 <= v8)
          v8 = (v8 + 1 >> 3) * 7;
      }
      else {
        v8 = 0;
      }
      *(unsigned long *)(v4 + 0x58) = v8;
      *(unsigned long *)(v4 + 0x60) = 0;
      v5 = *(long *)(v4 + 0x40) + 1;
    }
    else {
      v5 = 0;
    }
    *(long *)(v4 + 0x40) = v5;
    if (*(long *)(v4 + 0x68)) goto label_1062f9724;
    *(unsigned long *)(v4 + 0x68) = 0xffffffffffffffff;
    v5 = *(long *)(v4 + 0x88);
    if (v5) { // branch-flip
      v6 = *(long **)(v4 + 0x70);
      v7 = &v6[1];
      v9 = *v6;
      v8 = CONCAT17(-(0 <= v9),CONCAT16(-('\0' <= (char)((unsigned long)v9 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v9 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v9 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v9 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v9 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v9 >> 8)),-('\0' <= (char)v9)))))))) & 0x8080808080808080;
      do {
        while (!v8) {
          v3 = &v7[1];
          v9 = *v7;
          v6 = &v6[-8];
          v8 = CONCAT17(-(0 <= v9),CONCAT16(-('\0' <= (char)((unsigned long)v9 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v9 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v9 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v9 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v9 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v9 >> 8)),-('\0' <= (char)v9)))))))) & 0x8080808080808080;
          v7 = v3;
        }
        v1 = (v8 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v8 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v2 = (unsigned long *)((long)v6 + (0xfffffffffffffff8 - (LZCOUNT(v1 >> 0x20 | v1 << 0x20) & 0x78U)));
        v3 = (long *)*v2;
        v9 = *v3;
        *v3 = v9 + -1;
        LORelease();
        if (v9 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(v2);
        }
        v8 = v8 - 1 & v8;
        v5 -= 1;
      } while (v5);
      v8 = *(unsigned long *)(v4 + 0x78);
      if (v8) { // branch-flip
        _quirks_memset.memset(*(unsigned long *)(v4 + 0x70),0xff,v8 + 9);
        if (8 <= v8)
          v8 = (v8 + 1 >> 3) * 7;
      }
      else {
        v8 = 0;
      }
      *(unsigned long *)(v4 + 0x80) = v8;
      *(unsigned long *)(v4 + 0x88) = 0;
      v5 = *(long *)(v4 + 0x68) + 1;
    }
    else {
      v5 = 0;
    }
    *(long *)(v4 + 0x68) = v5;
    if (!*(long *)(v4 + 0x90)) {
      *(unsigned long *)(v4 + 0x90) = 0xffffffffffffffff;
      v5 = 0;
      if (*(long *)(v4 + 0xb0)) {
        v8 = *(unsigned long *)(v4 + 0xa0);
        if (v8) { // branch-flip
          _quirks_memset.memset(*(unsigned long *)(v4 + 0x98),0xff,v8 + 9);
          if (8 <= v8)
            v8 = (v8 + 1 >> 3) * 7;
          v5 = *(long *)(v4 + 0x90) + 1;
        }
        else {
          v5 = 0;
          v8 = 0;
        }
        *(unsigned long *)(v4 + 0xa8) = v8;
        *(unsigned long *)(v4 + 0xb0) = 0;
      }
      *(long *)(v4 + 0x90) = v5;
      if (!*(long *)(v4 + 0xe8)) {
        *(unsigned long *)(v4 + 0xe8) = 0xffffffffffffffff;
        v5 = 0;
        if (*(long *)(v4 + 0x108)) {
          v8 = *(unsigned long *)(v4 + 0xf8);
          if (v8) { // branch-flip
            _quirks_memset.memset(*(unsigned long *)(v4 + 0xf0),0xff,v8 + 9);
            if (8 <= v8)
              v8 = (v8 + 1 >> 3) * 7;
            v5 = *(long *)(v4 + 0xe8) + 1;
          }
          else {
            v5 = 0;
            v8 = 0;
          }
          *(unsigned long *)(v4 + 0x100) = v8;
          *(unsigned long *)(v4 + 0x108) = 0;
        }
        *(long *)(v4 + 0xe8) = v5;
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e468); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e480);
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994e468);
}
