// Generated c pseudocode; not original source.
// Address: 0x1002db28c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsr_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeINtNtB7_14fragment_index10FragmentIdNtNtB7_5delta7DeltaIdENtNtBZ_5btree11BTreeNodeIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(long *a0) // return-dupe x3
{
  long *v1; // x8
  unsigned long v2; // x14 | x9
  int v3; // w9
  unsigned long v4; // tmp
  long *v5; // stack - 0x70 | stack - 0x88 | w23 | w8 | x0 | x20
  char v6 [16]; // q0 | ram 0x107bbb738 | stack - 0x68 | stack - 0x70
  char v7 [8]; // stack - 0x78
  unsigned char *v8; // x0
  unsigned long v9; // d0 | x0 | x10 | x12 | x13 | x8
  long *v10; // stack - 0x70 | stack - 0x78 | stack - 0x80 | x0 | x1 | x20
  void *v11; // pc | x8
  unsigned long v12; // x10
  unsigned long v13; // stack - 0x90 | x10 | x11
  unsigned long v14; // x12 | x13
  unsigned char v15; // b0 | d0 | h0 | s0 | w14 | w27
  long v16; // x15
  long v17; // x19
  long *v18; // stack - 0x70 | stack - 0x78 | stack - 0x80 | x0 | x20
  unsigned int *v19; // x21
  unsigned int *v20; // x0 | x21
  int v21; // stack - 0x84 | w23
  unsigned char v22; // w24
  int v23; // w25
  unsigned long v24; // x26
  unsigned char v25; // w27
  unsigned char v26; // b0 | d0 | h0 | s0 | w27
  char v27 [16]; // d0 | q0 | x1:x0
  long v28; // d0 | tmp_ldxn | x0 | x11 | x8 | x9
  long v29; // d0 | x12 | x8
  unsigned long v30; // d2
  long *v31; // stack - 0x70 | stack - 0x80 | x20
  
  v8 = (unsigned char *)(*dat_1099fccf8)();
  if (*v8 & 1)
    return;
  v17 = *(long *)(*dat_1099fcd10)();
  if (!v17) {
    v28 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle17inert_replacement(a0);
    v29 = *a0;
    *a0 = v28;
    __RINvNtCs3D23YHuNlAj_7deltadb7storage39drop_without_storage_reference_countingNtNtB2_5state13ArcNodeHandleECs8hsSsqM5tuH_9delta_app(v29);
    v5 = &dat_10739602f;
    v31 = (long *)0xb8;
    *(unsigned long *)&v6[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
    *(unsigned long *)v6 = (unsigned long)&v5;
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1073960e7,v6,0x1095057c0);
    goto label_1002db788;
  }
  if (!*(char *)(v17 + 0x139))
    return;
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext9ensure_rc(&v5,v17,a0);
  if ((int)v5 != 1) { // branch-flip
    v9 = *(unsigned long *)(v17 + 0x40);
    if (0x7fffffffffffffff <= v9) goto label_1002db7b4;
    v21 = ((int *)&v5)[1];
    v25 = 0x95;
    *(unsigned long *)(v17 + 0x40) = v9 + 1;
    if (*(long *)(v17 + 0x60)) {
      v28 = 0;
      v14 = (*a0 + 0x10) * 0x517cc1b727220a95;
      v29 = *(long *)(v17 + 0x48);
      v13 = *(unsigned long *)(v17 + 0x50);
      v15 = v14 >> 0x39;
      v14 &= v13;
      v30 = *(unsigned long *)(v29 + v14);
      v2 = CONCAT17(-((unsigned char)((unsigned long)v30 >> 0x38) == v15),CONCAT16(-((unsigned char)((unsigned long)v30 >> 0x30) == v15),CONCAT15(-((unsigned char)((unsigned long)v30 >> 0x28) == v15),CONCAT14(-((unsigned char)((unsigned long)v30 >> 0x20) == v15),CONCAT13(-((unsigned char)((unsigned long)v30 >> 0x18) == v15),CONCAT12(-((unsigned char)((unsigned long)v30 >> 0x10) == v15),CONCAT11(-((unsigned char)((unsigned long)v30 >> 8) == v15),-((unsigned char)v30 == v15)))))))) & 0x8080808080808080;
      while( true ) {
        if (v2) {
          v4 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
          v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
          v16 = v29 + (v14 + ((unsigned long)LZCOUNT(v4 >> 0x20 | v4 << 0x20) >> 3) & v13) * -0x10;
          if (*a0 != *(long *)(v16 + -0x10)) {
            v2 = v2 - 1 & v2;
            continue;
          }
          v3 = *(int *)(v16 + -8);
          *(unsigned long *)(v17 + 0x40) = v9;
          v22 = v3 != 0 & *(unsigned char *)(v17 + 0x138);
          goto label_1002db4ac;
        }
        if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v30 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v30 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v30 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v30 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v30 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v30 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v30 >> 8) == '\xff'),-((char)v30 == '\xff')))))))),1) & 1) break;
        v28 += 8;
        v14 = v14 + v28 & v13;
        v30 = *(unsigned long *)(v29 + v14);
        v2 = CONCAT17(-((unsigned char)((unsigned long)v30 >> 0x38) == v15),CONCAT16(-((unsigned char)((unsigned long)v30 >> 0x30) == v15),CONCAT15(-((unsigned char)((unsigned long)v30 >> 0x28) == v15),CONCAT14(-((unsigned char)((unsigned long)v30 >> 0x20) == v15),CONCAT13(-((unsigned char)((unsigned long)v30 >> 0x18) == v15),CONCAT12(-((unsigned char)((unsigned long)v30 >> 0x10) == v15),CONCAT11(-((unsigned char)((unsigned long)v30 >> 8) == v15),-((unsigned char)v30 == v15)))))))) & 0x8080808080808080;
      }
    }
    *(unsigned long *)(v17 + 0x40) = v9;
    v22 = *(unsigned char *)(v17 + 0x138) & 1;
label_1002db4ac:
    v24 = 0;
    if ((((int *)&v5)[1] != 1) || (v24 = 0, v22)) {
label_1002db4f8:
      v23 = v21 + -1;
      *(unsigned __int128 *)v27 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle10borrow_mut(a0,v17);
      v10 = SUB168(*(unsigned __int128 *)v27,8);
      v20 = SUB168(*(unsigned __int128 *)v27,0);
      *v20 = 1;
      v20[1] = v23;
      if (!*(long *)(v17 + 0x40)) {
        *(unsigned long *)(v17 + 0x40) = 0xffffffffffffffff;
        v28 = *(long *)*a0;
        *(long *)*a0 = v28 + 1;
        if (0 <= v28) {
          v28 = 0;
          a0 = (long *)*a0;
          *(unsigned long *)v6 = (unsigned long)a0;
          v13 = (long)&a0[2] * 0x517cc1b727220a95;
          v15 = v13 >> 0x38;
          v25 = v15 >> 1;
          v1 = *(long **)(v17 + 0x48);
          v2 = *(unsigned long *)(v17 + 0x50);
          v26 = v15 >> 1;
          v14 = v13 & v2;
          v30 = *(unsigned long *)((long)v1 + v14);
          v9 = CONCAT17(-((unsigned char)((unsigned long)v30 >> 0x38) == v26),CONCAT16(-((unsigned char)((unsigned long)v30 >> 0x30) == v26),CONCAT15(-((unsigned char)((unsigned long)v30 >> 0x28) == v26),CONCAT14(-((unsigned char)((unsigned long)v30 >> 0x20) == v26),CONCAT13(-((unsigned char)((unsigned long)v30 >> 0x18) == v26),CONCAT12(-((unsigned char)((unsigned long)v30 >> 0x10) == v26),CONCAT11(-((unsigned char)((unsigned long)v30 >> 8) == v26),-((unsigned char)v30 == v26)))))))) & 0x8080808080808080;
          while( true ) {
            if (!v9) {
              if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v30 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v30 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v30 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v30 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v30 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v30 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v30 >> 8) == '\xff'),-((char)v30 == '\xff')))))))),1) & 1)) {
                v28 += 8;
                v14 = v14 + v28 & v2;
                v30 = *(unsigned long *)((long)v1 + v14);
                v9 = CONCAT17(-((unsigned char)((unsigned long)v30 >> 0x38) == v26),CONCAT16(-((unsigned char)((unsigned long)v30 >> 0x30) == v26),CONCAT15(-((unsigned char)((unsigned long)v30 >> 0x28) == v26),CONCAT14(-((unsigned char)((unsigned long)v30 >> 0x20) == v26),CONCAT13(-((unsigned char)((unsigned long)v30 >> 0x18) == v26),CONCAT12(-((unsigned char)((unsigned long)v30 >> 0x10) == v26),CONCAT11(-((unsigned char)((unsigned long)v30 >> 8) == v26),-((unsigned char)v30 == v26)))))))) & 0x8080808080808080;
                continue;
              }
              if (!*(long *)(v17 + 0x58)) goto label_1002db7d8;
              v13 = v2 & v13;
              v28 = *(long *)((long)v1 + v13);
              v9 = CONCAT17(-(v28 < 0),CONCAT16(-((char)((unsigned long)v28 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v28 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v28 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v28 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v28 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v28 >> 8) < '\0'),-((char)v28 < '\0'))))))));
              v25 = v15 >> 1;
              v15 >>= 1;
              goto label_1002db618;
            }
            v4 = (v9 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v9 >> 7 & 0xff00ff00ff00ff) << 8;
            v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
            if ((long *)v1[(v14 + ((unsigned long)LZCOUNT(v4 >> 0x20 | v4 << 0x20) >> 3) & v2) * -2 + -2] == a0) {
              v28 = *a0;
              *a0 = v28 + -1;
              LORelease();
              if (v28 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(v6);
              }
              *(long *)(v17 + 0x40) = *(long *)(v17 + 0x40) + 1;
              goto label_1002db5f8;
            }
            v9 = v9 - 1 & v9;
          }
        }
        (*(void *)SoftwareBreakpoint(1,0x1002db8a4))(); // jump-as-call, return-dupe
        return;
      }
      goto label_1002db7c0;
    }
    v10 = (long *)__RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v17,a0);
    if (!v10) {
      v24 = 1;
      goto label_1002db4f8;
    }
    v9 = __RNvMse_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext33unloadable_node_discard_is_active(v17);
    if (v9 & 1) {
      *(unsigned long *)v6 = (unsigned long)v10;
      __RNvMse_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext30record_unloadable_node_discard(v17,v6);
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v6);
      v24 = 0;
      v18 = v10;
      goto label_1002db4f8;
    }
    v5 = v10;
    *(unsigned long *)&v6[8] = (unsigned long)__RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    *(unsigned long *)v6 = (unsigned long)&v5;
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x107395fde,v6,0x109505718);
label_1002db87c:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109505760);
label_1002db888:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109505748);
  }
  else {
    v9 = __RNvMse_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext33unloadable_node_discard_is_active(v17);
    v18 = v31;
    if (v9 & 1) { // branch-flip
      v11 = *(void **)(*v31 + 0x20);
      memcpy(&v6,&dat_107bbb738,0x10);
      if (!(*v11)(v31,v6)) goto label_1002db788;
      *(unsigned long *)v6 = (unsigned long)v18;
      *(unsigned __int128 *)v27 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle10borrow_mut(a0,v17);
      v10 = SUB168(*(unsigned __int128 *)v27,8);
      __RNvMse_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext30record_unloadable_node_discard(v17,v6);
      v20 = SUB168(*(unsigned __int128 *)v27,0);
      if (!*(long *)(v17 + 0x20)) {
        *(unsigned long *)(v17 + 0x20) = 0xffffffffffffffff;
        __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState22remove_unloadable_node(*(unsigned long *)(v17 + 0x28),SUB168(*(unsigned __int128 *)v27,0));
        *(long *)(v17 + 0x20) = *(long *)(v17 + 0x20) + 1;
        *v10 = *v10 + 1;
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v6);
        return;
      }
    }
    else {
label_1002db788:
      *(unsigned long *)&v6[8] = (unsigned long)__RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      *(unsigned long *)v6 = (unsigned long)v7;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x107396009,v6,0x1095057a8);
label_1002db7b4:
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x109505700);
label_1002db7c0:
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109505778);
      v10 = v18;
      v20 = v19;
    }
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109505790);
    v13 = v12;
label_1002db7d8:
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcNodeHandleNtBU_9DirtyKindEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1L_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBW_(v17 + 0x48,1,v17 + 0x68,1);
    v1 = *(long **)(v17 + 0x48);
    v2 = *(unsigned long *)(v17 + 0x50);
    v13 = v2 & v13;
    v28 = *(long *)((long)v1 + v13);
    v9 = CONCAT17(-(v28 < 0),CONCAT16(-((char)((unsigned long)v28 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v28 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v28 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v28 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v28 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v28 >> 8) < '\0'),-((char)v28 < '\0'))))))));
    v15 = v25;
label_1002db618:
    if (!v9) {
      v28 = 8;
      do {
        v13 = v13 + v28 & v2;
        v29 = *(long *)((long)v1 + v13);
        v9 = CONCAT17(-(v29 < 0),CONCAT16(-((char)((unsigned long)v29 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v29 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v29 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v29 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v29 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v29 >> 8) < '\0'),-((char)v29 < '\0'))))))));
        v28 += 8;
        v25 = v15;
      } while (!v9);
    }
    v9 = (v9 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v9 & 0x5555555555555555) << 1;
    v9 = (v9 & 0xcccccccccccccccc) >> 2 | (v9 & 0x3333333333333333) << 2;
    v9 = (v9 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v9 & 0xf0f0f0f0f0f0f0f) << 4;
    v9 = (v9 & 0xff00ff00ff00ff00) >> 8 | (v9 & 0xff00ff00ff00ff) << 8;
    v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
    v9 = v13 + ((unsigned long)LZCOUNT(v9 >> 0x20 | v9 << 0x20) >> 3) & v2;
    v13 = ((char *)v1)[v9];
    if ('\0' <= ((char *)v1)[v9]) {
      v28 = *v1;
      v9 = CONCAT17(-(v28 < 0),CONCAT16(-((char)((unsigned long)v28 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v28 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v28 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v28 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v28 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v28 >> 8) < '\0'),-((char)v28 < '\0'))))))));
      v9 = (v9 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v9 & 0x5555555555555555) << 1;
      v9 = (v9 & 0xcccccccccccccccc) >> 2 | (v9 & 0x3333333333333333) << 2;
      v9 = (v9 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v9 & 0xf0f0f0f0f0f0f0f) << 4;
      v9 = (v9 & 0xff00ff00ff00ff00) >> 8 | (v9 & 0xff00ff00ff00ff) << 8;
      v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
      v9 = (unsigned long)LZCOUNT(v9 >> 0x20 | v9 << 0x20) >> 3;
      v13 = ((unsigned char *)v1)[v9];
    }
    ((unsigned char *)v1)[v9] = v25;
    ((unsigned char *)v1)[(v9 - 8 & v2) + 8] = v25;
    v1[v9 * -2 + -2] = (long)a0;
    *(unsigned int *)&v1[v9 * -2 + -1] = 1;
    *(int *)((long)v1 + v9 * -0x10 + -4) = v21;
    *(long *)v27 = *(long *)(v17 + 0x58) - (v13 & 1);
    *(long *)&v27[8] = *(long *)(v17 + 0x60) + 1;
    *(char (*)[16])(v17 + 0x58) = *(unsigned __int128 *)v27;
    *(long *)(v17 + 0x40) = *(long *)(v17 + 0x40) + 1;
label_1002db5f8:
    if (v23) {
label_1002db70c:
      *v10 = *v10 + 1;
      return;
    }
    if (v22 & 1) {
      if (!*(long *)(v17 + 0xe8)) {
        *(unsigned long *)(v17 + 0xe8) = 0xffffffffffffffff;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb7storage5state6NodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8hsSsqM5tuH_9delta_app(v17 + 0xf0,*(unsigned long *)&v20[2]);
        *(long *)(v17 + 0xe8) = *(long *)(v17 + 0xe8) + 1;
        goto label_1002db70c;
      }
      goto label_1002db87c;
    }
    if (v24 & 1) {
      if (!*(long *)(v17 + 0x20)) {
        *(unsigned long *)(v17 + 0x20) = 0xffffffffffffffff;
        __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState11remove_node(*(unsigned long *)(v17 + 0x28),v20);
        *(long *)(v17 + 0x20) = *(long *)(v17 + 0x20) + 1;
        __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB4_10NodeHandle6unload(v20);
        goto label_1002db70c;
      }
      goto label_1002db888;
    }
    if (!*(long *)(v17 + 0x20)) {
      *(unsigned long *)(v17 + 0x20) = 0xffffffffffffffff;
      __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState22remove_unloadable_node(*(unsigned long *)(v17 + 0x28),v20);
      *(long *)(v17 + 0x20) = *(long *)(v17 + 0x20) + 1;
      goto label_1002db70c;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109505730);
  (*(void *)SoftwareBreakpoint(1,0x1002db8a4))();
  return;
}
