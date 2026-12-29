// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::legacy_import::write
// Address: 0x102f9d928; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCs22YO9kUvf1T_14worktree_mount13legacy_import5write(unsigned long a0,char (*a1)[16]) // return-dupe
{
  unsigned long v1; // tmp
  long *v2; // stack - 0xa0 | stack - 0xb0 | x21 | x8
  long *v3; // stack - 0xa0 | x21
  char v4 [16]; // d0 | q0 | ram 0x107e6d338 | stack - 0x90
  long v5; // tmp_ldxn | x1 | x22 | x8
  unsigned long v6; // x0
  long v7; // tmp_ldxn | x1 | x19 | x21 | x8 | x9
  long *v8; // x20 | x23 | x24
  long *v9; // x23 | x24
  long *v10; // x24
  long *v11; // x24
  unsigned long v12; // x26 | x8
  long v13; // d0
  unsigned __int128 v14; // x1:x0
  unsigned long v15; // stack - 0x98 | stack - 0xa8 | x20
  unsigned long v16; // stack - 0x98 | x20
  long v17; // d1 | stack - 0x80
  long v18; // q1 | stack - 0x78
  char v19 [16]; // q0 | stack - 0x70
  char v20 [16]; // q1 | stack - 0x60
  
  memcpy(&v4,&dat_107e6d338,0x10);
  __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction11ensure_rootNtNtCs22YO9kUvf1T_14worktree_mount13legacy_import23WorktreeMountStoreStateNvYB1e_NtNtCs8Mbv00yxnRz_4core7default7Default7defaultEB1i_(&v3,a0,v4);
  if (!v3) {
    v7 = *(long *)&(*a1)[8];
    if (v7) {
      v5 = *(long *)&a1[1][8];
      if (v5) {
        v8 = *(long **)*a1;
        v9 = &v8[1];
        v13 = *v8;
        v12 = CONCAT17(-(0 <= v13),CONCAT16(-('\0' <= (char)((unsigned long)v13 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v13 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v13 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v13 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v13 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v13 >> 8)),-('\0' <= (char)v13)))))))) & 0x8080808080808080;
        do {
          while (!v12) {
            v10 = &v9[1];
            v13 = *v9;
            v8 = &v8[-0x178];
            v12 = CONCAT17(-(0 <= v13),CONCAT16(-('\0' <= (char)((unsigned long)v13 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v13 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v13 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v13 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v13 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v13 >> 8)),-('\0' <= (char)v13)))))))) & 0x8080808080808080;
            v9 = v10;
          }
          v1 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
          v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
          v12 = v12 - 1 & v12;
          v5 -= 1;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&v8[-(int)((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) * 0x2fL + -0x2f]);
        } while (v5);
      }
      v5 = v7 * 0x179 + 0x181;
      if (v5)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(long *)*a1 + v7 * -0x178 + -0x178,v5,8);
    }
    v7 = *(long *)&a1[2][8];
    if (v7) {
      v12 = v7 * 0x11 & 0xfffffffffffffff8;
      v7 = v12 + v7 + 0x21;
      if (v7)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*(long *)a1[2] - v12) + -0x18,v7,8);
    }
    return v16;
  }
  v2 = v3;
  v15 = v16;
  *(unsigned __int128 *)v4 = *a1;
  v17 = *(long *)a1[1];
  v18 = *(long *)&a1[1][8];
  *(unsigned __int128 *)v19 = a1[2];
  *(unsigned __int128 *)v20 = a1[3];
  v7 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceCs22YO9kUvf1T_14worktree_mount(0);
  if (v7) {
    if (!*(long *)(v7 + 0x68)) {
      *(unsigned long *)(v7 + 0x68) = 0xffffffffffffffff;
      v5 = *v3;
      *v3 = v5 + 1;
      if (0 <= v5) {
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcRootHandleuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs22YO9kUvf1T_14worktree_mount(v7 + 0x70,v3);
        *(long *)(v7 + 0x68) = *(long *)(v7 + 0x68) + 1;
        v14 = __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcRootHandle10borrow_mut(&v2,v7);
        v8 = (long *)*SUB168(v14,0);
        v7 = v8[1];
        if (v7) {
          v5 = v8[3];
          if (v5) {
            v9 = (long *)*v8;
            v10 = &v9[1];
            v13 = *v9;
            v12 = CONCAT17(-(0 <= v13),CONCAT16(-('\0' <= (char)((unsigned long)v13 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v13 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v13 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v13 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v13 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v13 >> 8)),-('\0' <= (char)v13)))))))) & 0x8080808080808080;
            do {
              while (!v12) {
                v11 = &v10[1];
                v13 = *v10;
                v9 = &v9[-0x178];
                v12 = CONCAT17(-(0 <= v13),CONCAT16(-('\0' <= (char)((unsigned long)v13 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v13 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v13 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v13 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v13 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v13 >> 8)),-('\0' <= (char)v13)))))))) & 0x8080808080808080;
                v10 = v11;
              }
              v1 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
              v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
              v12 = v12 - 1 & v12;
              v5 -= 1;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueTNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBE_19WorktreeMountRecordEEBE_(&v9[-(int)((unsigned long)LZCOUNT(v1 >> 0x20 | v1 << 0x20) >> 3) * 0x2fL + -0x2f]);
            } while (v5);
          }
          v5 = v7 * 0x179 + 0x181;
          if (v5)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v8 + v7 * -0x178 + -0x178,v5,8);
        }
        v7 = v8[5];
        if (v7) {
          v12 = v7 * 0x11 & 0xfffffffffffffff8;
          v7 = v12 + v7 + 0x21;
          if (v7)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((v8[4] - v12) + -0x18,v7,8);
        }
        *v8 = *(unsigned long *)v4;
        v8[1] = *(unsigned long *)&v4[8];
        v8[2] = v17;
        v8[3] = v18;
        *(char (*)[16])&v8[4] = *(unsigned __int128 *)v19;
        *(char (*)[16])&v8[6] = *(unsigned __int128 *)v20;
        *SUB168(v14,8) = *SUB168(v14,8) + 1;
        v7 = *v2;
        *v2 = v7 + -1;
        LORelease();
        if (v7 != 1)
          return 0;
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&v2);
        return 0;
      }
      v6 = (*(void *)SoftwareBreakpoint(1,0x102f9dc04))(); // jump-as-call, return-dupe
      return v6;
    }
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(s_109683268);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transaction",0x1c,s_109682900);
  v6 = (*(void *)SoftwareBreakpoint(1,0x102f9dc04))();
  return v6;
}
