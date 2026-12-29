// Generated c pseudocode; not original source.
// Address: 0x1002daf38; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsq_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBZ_13cow_btree_map16CowBTreeMapEntryuNtBX_11BTreeNodeIdENtB5_16StorageAllocatorEENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(unsigned long *a0)
{
  long *v1; // x8
  unsigned long v2; // x9
  unsigned long v3; // tmp
  long *v4; // stack - 0x58 | w22 | w8 | x0 | x21
  unsigned long v5; // stack - 0x48 | stack - 0x50 | x8
  long v6; // d0 | tmp_ldxn | x11 | x8
  long *v7; // stack - 0x58 | stack - 0x60 | x0 | x21
  long *v8; // stack - 0x68 | x1 | x23
  unsigned long v9; // d0 | stack - 0x70 | x10
  unsigned long v10; // x10
  unsigned long v11; // d0 | x11 | x12 | x13
  unsigned long v12; // x12
  long v13; // tmp_ldxn | x19 | x8
  unsigned int *v14; // x0 | x20
  unsigned int *v15; // x0 | x20
  unsigned char v16; // w21
  unsigned char v17; // w21
  unsigned char v18; // b0 | d0 | h0 | s0 | w21
  int v19; // stack - 0x54 | w22
  char v20 [16]; // d0 | q0 | x1:x0
  long v21; // d0
  unsigned long v22; // d2
  unsigned long v23; // stack - 0x50 | x8
  
  v13 = *(long *)(*dat_1099fcd10)();
  if (!v13)
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactionstream did not contain valid UTF-8delta_app::DeltaWindowinspector::InspectorDelegateHandledelta_app::invite_members_modal::InviteMembersModalinspector::history_model::HistoryModel",0x1c,0x1095056e8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  if (*(unsigned char *)(v13 + 0x139) & 1) { // branch-flip
    __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext9ensure_rc(&v4,v13,a0);
    if ((int)v4 != 1) { // branch-flip
      v19 = ((int *)&v4)[1];
      *(unsigned __int128 *)v20 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle10borrow_mut(a0,v13);
      v8 = SUB168(*(unsigned __int128 *)v20,8);
      v15 = SUB168(*(unsigned __int128 *)v20,0);
      if (!*(long *)(v13 + 0x40)) {
        *(unsigned long *)(v13 + 0x40) = 0xffffffffffffffff;
        v7 = (long *)*a0;
        v6 = *v7;
        *v7 = v6 + 1;
        if (0 <= v6) {
          v6 = 0;
          v9 = (long)&v7[2] * 0x517cc1b727220a95;
          a0 = (unsigned long *)(v9 >> 0x39);
          v18 = v9 >> 0x38;
          v17 = v18 >> 1;
          v16 = v18 >> 1;
          v1 = *(long **)(v13 + 0x48);
          v2 = *(unsigned long *)(v13 + 0x50);
          v18 >>= 1;
          v12 = v9 & v2;
          v22 = *(unsigned long *)((long)v1 + v12);
          v11 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v18),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v18),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v18),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v18),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v18),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v18),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v18),-((unsigned char)v22 == v18)))))))) & 0x8080808080808080;
          while( true ) {
            v4 = v7;
            if (!v11) {
              if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v22 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v22 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v22 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v22 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v22 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v22 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v22 >> 8) == '\xff'),-((char)v22 == '\xff')))))))),1) & 1)) {
                v6 += 8;
                v12 = v12 + v6 & v2;
                v22 = *(unsigned long *)((long)v1 + v12);
                v11 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v18),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v18),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v18),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v18),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v18),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v18),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v18),-((unsigned char)v22 == v18)))))))) & 0x8080808080808080;
                continue;
              }
              v14 = v15;
              if (!*(long *)(v13 + 0x58)) goto label_1002db1b0;
              v9 = v2 & v9;
              v6 = *(long *)((long)v1 + v9);
              v11 = CONCAT17(-(v6 < 0),CONCAT16(-((char)((unsigned long)v6 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v6 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v6 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v6 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v6 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v6 >> 8) < '\0'),-((char)v6 < '\0'))))))));
              goto label_1002db1e8;
            }
            v3 = (v11 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v11 >> 7 & 0xff00ff00ff00ff) << 8;
            v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
            if ((long *)v1[(v12 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v2) * -2 + -2] == v7) {
              v6 = *v7;
              *v7 = v6 + -1;
              LORelease();
              if (v6 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v4);
              }
              goto label_1002db134;
            }
            v11 = v11 - 1 & v11;
          }
        }
        (*(void *)SoftwareBreakpoint(1,0x1002db234))(); // jump-as-call, return-dupe
        return;
      }
    }
    else {
      v5 = v23;
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("failed to fetch node refcountdelta",0x1d,&v5,0x109503c90,0x109503ad8);
    }
    *(unsigned __int128 *)v20 = __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109503af0);
    v8 = SUB168(*(unsigned __int128 *)v20,8);
    v7 = SUB168(*(unsigned __int128 *)v20,0);
    v9 = v10;
label_1002db1b0:
    v16 = (unsigned char)a0;
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcNodeHandleNtBU_9DirtyKindEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1L_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBW_(v13 + 0x48,1,v13 + 0x68,1);
    v1 = *(long **)(v13 + 0x48);
    v2 = *(unsigned long *)(v13 + 0x50);
    v9 = v2 & v9;
    v6 = *(long *)((long)v1 + v9);
    v11 = CONCAT17(-(v6 < 0),CONCAT16(-((char)((unsigned long)v6 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v6 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v6 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v6 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v6 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v6 >> 8) < '\0'),-((char)v6 < '\0'))))))));
    v15 = v14;
    v17 = v16;
label_1002db1e8:
    if (!v11) {
      v6 = 8;
      do {
        v9 = v9 + v6 & v2;
        v21 = *(long *)((long)v1 + v9);
        v11 = CONCAT17(-(v21 < 0),CONCAT16(-((char)((unsigned long)v21 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v21 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v21 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v21 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v21 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v21 >> 8) < '\0'),-((char)v21 < '\0'))))))));
        v6 += 8;
        v16 = v17;
      } while (!v11);
    }
    v11 = (v11 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v11 & 0x5555555555555555) << 1;
    v11 = (v11 & 0xcccccccccccccccc) >> 2 | (v11 & 0x3333333333333333) << 2;
    v11 = (v11 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v11 & 0xf0f0f0f0f0f0f0f) << 4;
    v11 = (v11 & 0xff00ff00ff00ff00) >> 8 | (v11 & 0xff00ff00ff00ff) << 8;
    v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
    v9 = v9 + ((unsigned long)LZCOUNT(v11 >> 0x20 | v11 << 0x20) >> 3) & v2;
    v11 = ((char *)v1)[v9];
    if ('\0' <= ((char *)v1)[v9]) {
      v6 = *v1;
      v9 = CONCAT17(-(v6 < 0),CONCAT16(-((char)((unsigned long)v6 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v6 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v6 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v6 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v6 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v6 >> 8) < '\0'),-((char)v6 < '\0'))))))));
      v9 = (v9 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v9 & 0x5555555555555555) << 1;
      v9 = (v9 & 0xcccccccccccccccc) >> 2 | (v9 & 0x3333333333333333) << 2;
      v9 = (v9 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v9 & 0xf0f0f0f0f0f0f0f) << 4;
      v9 = (v9 & 0xff00ff00ff00ff00) >> 8 | (v9 & 0xff00ff00ff00ff) << 8;
      v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
      v9 = (unsigned long)LZCOUNT(v9 >> 0x20 | v9 << 0x20) >> 3;
      v11 = ((unsigned char *)v1)[v9];
    }
    ((unsigned char *)v1)[v9] = v16;
    ((unsigned char *)v1)[(v9 - 8 & v2) + 8] = v16;
    v1[v9 * -2 + -2] = (long)v7;
    *(unsigned int *)&v1[v9 * -2 + -1] = 1;
    *(int *)((long)v1 + v9 * -0x10 + -4) = v19;
    *(long *)v20 = *(long *)(v13 + 0x58) - (v11 & 1);
    *(long *)&v20[8] = *(long *)(v13 + 0x60) + 1;
    *(char (*)[16])(v13 + 0x58) = *(unsigned __int128 *)v20;
label_1002db134:
    *(long *)(v13 + 0x40) = *(long *)(v13 + 0x40) + 1;
    *v15 = 1;
    v15[1] = v19 + 1;
    v13 = *v7;
    *v7 = v13 + 1;
    if (0 <= v13) {
      *v8 = *v8 + 1;
      return;
    }
  }
  else {
    v13 = *(long *)*a0;
    *(long *)*a0 = v13 + 1;
    if (0 <= v13)
      return;
  }
  (*(void *)SoftwareBreakpoint(1,0x1002db234))();
  return;
}
