// Generated c pseudocode; not original source.
// Address: 0x1002e5980; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBZ_5btree11BTreeNodeIdB20_NtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E8make_mutCs8hsSsqM5tuH_9delta_app(long *a0)
{
  long *v1; // x8
  unsigned long v2; // x9
  int v3; // stack - 0x64 | w25 | w8
  unsigned long v4; // tmp
  long *v5; // stack - 0x68 | w25 | w8 | x0 | x21 | x22
  unsigned long v6; // stack - 0x58 | stack - 0x60 | x8
  long v7; // d0 | tmp_ldxn | x0 | x10 | x11 | x8
  long *v8; // x0 | x1 | x20
  unsigned long v9; // d0 | x10 | x12 | x13
  unsigned long v10; // d0 | x11 | x12
  unsigned long v11; // x10 | x13 | x26
  long v12; // x19 | x8
  long *v13; // x0 | x1 | x20
  long *v14; // stack - 0x68 | x0 | x22
  unsigned char v15; // b0 | d0 | h0 | s0 | w23
  unsigned long v16; // x0 | x23
  unsigned char v17; // b0 | d0 | h0 | s0 | w24
  unsigned long v18; // x24
  char v19 [16]; // d0 | q0
  char v20 [16]; // d0 | q0 | x1:x0
  long v21; // d0
  unsigned long v22; // d2
  unsigned long v23; // stack - 0x60 | x8
  
  v12 = *(long *)(*dat_1099fcd10)();
  if (!v12) {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactionstream did not contain valid UTF-8delta_app::DeltaWindowinspector::InspectorDelegateHandledelta_app::invite_members_modal::InviteMembersModalinspector::history_model::HistoryModel",0x1c,0x109505828);
    (*(void *)SoftwareBreakpoint(1,0x1002e6004))(); // jump-as-call, return-dupe
    return;
  }
  v8 = (long *)__RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext13ensure_loaded(v12,a0);
  if (!v8) {
    if (*(unsigned char *)(v12 + 0x139) & 1) {
      __RNvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB5_25StorageTransactionContext9ensure_rc(&v5,v12,a0);
      if ((int)v5 == 1) goto label_1002e5eb4;
      v3 = ((int *)&v5)[1];
      *(unsigned __int128 *)v20 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle10borrow_mut(a0,v12);
      v8 = SUB168(*(unsigned __int128 *)v20,8);
      v14 = SUB168(*(unsigned __int128 *)v20,0);
      if (!(v3 + -1)) {
        if (*(long *)(v12 + 0x40)) goto label_1002e5eec;
        *(unsigned long *)(v12 + 0x40) = 0xffffffffffffffff;
        v7 = *(long *)*a0;
        *(long *)*a0 = v7 + 1;
        if (0 <= v7) {
          v7 = 0;
          a0 = (long *)*a0;
          v18 = (long)&a0[2] * 0x517cc1b727220a95;
          v16 = v18 >> 0x39;
          v1 = *(long **)(v12 + 0x48);
          v2 = *(unsigned long *)(v12 + 0x50);
          v15 = v18 >> 0x39;
          v10 = v18 & v2;
          v22 = *(unsigned long *)((long)v1 + v10);
          v9 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v15),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v15),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v15),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v15),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v15),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v15),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v15),-((unsigned char)v22 == v15)))))))) & 0x8080808080808080;
          while( true ) {
            v5 = a0;
            if (!v9) {
              if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v22 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v22 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v22 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v22 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v22 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v22 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v22 >> 8) == '\xff'),-((char)v22 == '\xff')))))))),1) & 1) {
                if (!*(long *)(v12 + 0x58)) goto label_1002e5f04;
                v9 = v2 & v18;
                v7 = *(long *)((long)v1 + v9);
                v10 = CONCAT17(-(v7 < 0),CONCAT16(-((char)((unsigned long)v7 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v7 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v7 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v7 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v7 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v7 >> 8) < '\0'),-((char)v7 < '\0'))))))));
                goto label_1002e5cd0;
              }
              v7 += 8;
              v10 = v10 + v7 & v2;
              v22 = *(unsigned long *)((long)v1 + v10);
              v9 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v15),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v15),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v15),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v15),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v15),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v15),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v15),-((unsigned char)v22 == v15)))))))) & 0x8080808080808080;
              continue;
            }
            v11 = (v9 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v9 >> 7 & 0xff00ff00ff00ff) << 8;
            v11 = (v11 & 0xffff0000ffff0000) >> 0x10 | (v11 & 0xffff0000ffff) << 0x10;
            v11 = v10 + ((unsigned long)LZCOUNT(v11 >> 0x20 | v11 << 0x20) >> 3) & v2;
            if ((long *)v1[v11 * -2 + -2] == a0) {
              v7 = *a0;
              *a0 = v7 + -1;
              LORelease();
              if (v7 != 1) // branch-flip
                v3 = *(int *)&v1[v11 * -2 + -1];
              else {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v5);
                v3 = *(int *)&v1[v11 * -2 + -1];
              }
              if (v3 != 1) {
                *(long *)(v12 + 0x40) = *(long *)(v12 + 0x40) + 1;
                v7 = v14[2];
                goto label_1002e5c3c;
              }
              *(unsigned int *)&v1[v11 * -2 + -1] = 2;
              *(long *)(v12 + 0x40) = *(long *)(v12 + 0x40) + 1;
              v7 = v14[2];
              goto label_1002e5c3c;
            }
            v9 = v9 - 1 & v9;
          }
        }
        (*(void *)SoftwareBreakpoint(1,0x1002e6004))();
        return;
      }
      v18 = v14[2];
      v13 = v8;
      if (!v18) goto label_1002e5ee0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x118,8);
      if (v16) {
        __RNvXs6_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_14CowHashMapNodeNtNtB7_5btree11BTreeNodeIdB1e_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v16,v18);
        *(unsigned int *)v14 = 1;
        ((int *)v14)[1] = v3 + -1;
        if (*(long *)(v12 + 0x40)) goto label_1002e5ef8;
        *(unsigned long *)(v12 + 0x40) = 0xffffffffffffffff;
        v7 = *(long *)*a0;
        *(long *)*a0 = v7 + 1;
        if (0 <= v7) {
          v7 = 0;
          v14 = (long *)*a0;
          v11 = (long)&v14[2] * 0x517cc1b727220a95;
          v18 = v11 >> 0x39;
          v1 = *(long **)(v12 + 0x48);
          v2 = *(unsigned long *)(v12 + 0x50);
          v15 = v11 >> 0x38;
          v17 = v15 >> 1;
          v10 = v11 & v2;
          v22 = *(unsigned long *)((long)v1 + v10);
          v9 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v17),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v17),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v17),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v17),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v17),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v17),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v17),-((unsigned char)v22 == v17)))))))) & 0x8080808080808080;
          while( true ) {
            v5 = v14;
            if (!v9) {
label_1002e5bdc:
              if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v22 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v22 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v22 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v22 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v22 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v22 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v22 >> 8) == '\xff'),-((char)v22 == '\xff')))))))),1) & 1)) goto label_1002e5bec;
              if (*(long *)(v12 + 0x58)) { // branch-flip
                v11 = v2 & v11;
                v7 = *(long *)((long)v1 + v11);
                v9 = CONCAT17(-(v7 < 0),CONCAT16(-((char)((unsigned long)v7 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v7 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v7 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v7 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v7 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v7 >> 8) < '\0'),-((char)v7 < '\0'))))))));
              }
              else {
                __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcNodeHandleNtBU_9DirtyKindEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1L_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBW_(v12 + 0x48,1,v12 + 0x68,1);
                v1 = *(long **)(v12 + 0x48);
                v2 = *(unsigned long *)(v12 + 0x50);
                v11 = v2 & v11;
                v7 = *(long *)((long)v1 + v11);
                v9 = CONCAT17(-(v7 < 0),CONCAT16(-((char)((unsigned long)v7 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v7 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v7 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v7 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v7 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v7 >> 8) < '\0'),-((char)v7 < '\0'))))))));
              }
              if (!v9) {
                v7 = 8;
                do {
                  v11 = v11 + v7 & v2;
                  v21 = *(long *)((long)v1 + v11);
                  v9 = CONCAT17(-(v21 < 0),CONCAT16(-((char)((unsigned long)v21 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v21 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v21 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v21 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v21 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v21 >> 8) < '\0'),-((char)v21 < '\0'))))))));
                  v7 += 8;
                } while (!v9);
              }
              v9 = (v9 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v9 & 0x5555555555555555) << 1;
              v9 = (v9 & 0xcccccccccccccccc) >> 2 | (v9 & 0x3333333333333333) << 2;
              v9 = (v9 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v9 & 0xf0f0f0f0f0f0f0f) << 4;
              v9 = (v9 & 0xff00ff00ff00ff00) >> 8 | (v9 & 0xff00ff00ff00ff) << 8;
              v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
              v9 = v11 + ((unsigned long)LZCOUNT(v9 >> 0x20 | v9 << 0x20) >> 3) & v2;
              v10 = ((char *)v1)[v9];
              if ('\0' <= ((char *)v1)[v9]) {
                v7 = *v1;
                v9 = CONCAT17(-(v7 < 0),CONCAT16(-((char)((unsigned long)v7 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v7 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v7 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v7 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v7 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v7 >> 8) < '\0'),-((char)v7 < '\0'))))))));
                v9 = (v9 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v9 & 0x5555555555555555) << 1;
                v9 = (v9 & 0xcccccccccccccccc) >> 2 | (v9 & 0x3333333333333333) << 2;
                v9 = (v9 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v9 & 0xf0f0f0f0f0f0f0f) << 4;
                v9 = (v9 & 0xff00ff00ff00ff00) >> 8 | (v9 & 0xff00ff00ff00ff) << 8;
                v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
                v9 = (unsigned long)LZCOUNT(v9 >> 0x20 | v9 << 0x20) >> 3;
                v10 = ((unsigned char *)v1)[v9];
              }
              ((unsigned char *)v1)[v9] = v15 >> 1;
              ((unsigned char *)v1)[(v9 - 8 & v2) + 8] = v15 >> 1;
              v1[v9 * -2 + -2] = (long)v14;
              *(unsigned int *)&v1[v9 * -2 + -1] = 1;
              *(int *)((long)v1 + v9 * -0x10 + -4) = v3;
              *(long *)v20 = *(long *)(v12 + 0x58) - (v10 & 1);
              *(long *)&v20[8] = *(long *)(v12 + 0x60) + 1;
              *(char (*)[16])(v12 + 0x58) = *(unsigned __int128 *)v20;
              goto label_1002e5db4;
            }
label_1002e5bb0:
            v4 = (v9 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v9 >> 7 & 0xff00ff00ff00ff) << 8;
            v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
            if ((long *)v1[(v10 + ((unsigned long)LZCOUNT(v4 >> 0x20 | v4 << 0x20) >> 3) & v2) * -2 + -2] == v14) goto label_1002e5c44;
            v9 = v9 - 1 & v9;
          }
        }
        (*(void *)SoftwareBreakpoint(1,0x1002e6004))();
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x118); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *(unsigned __int128 *)v20 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(a0,v12);
    v13 = SUB168(*(unsigned __int128 *)v20,8);
    if (!(*(unsigned char *)(SUB168(*(unsigned __int128 *)v20,0) + 0x32) & 1)) {
      *v13 = *v13 + -1;
label_1002e5c70:
      *(unsigned __int128 *)v20 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(a0,v12);
      v8 = SUB168(*(unsigned __int128 *)v20,8);
      v14 = *(long **)(SUB168(*(unsigned __int128 *)v20,0) + 0x10);
      if (!v14) goto label_1002e5ee0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x118,8);
      if (!v16)
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x118);
      __RNvXs6_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_14CowHashMapNodeNtNtB7_5btree11BTreeNodeIdB1e_NtNtCs3D23YHuNlAj_7deltadb7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v16,v14);
      v7 = *v8 + -1;
      goto label_1002e5dc8;
    }
    v7 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle12strong_count(a0);
    *v13 = *v13 + -1;
    if (v7 != 1) goto label_1002e5c70;
    goto label_1002e5e00;
  }
  v5 = v8;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuereceived invalid response to pingdev.zed.Delta",0x2b,&v5,0x109503c90,0x109503b38);
  goto label_1002e5ea8;
label_1002e5bec:
  v7 += 8;
  v10 = v10 + v7 & v2;
  v22 = *(unsigned long *)((long)v1 + v10);
  v9 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v17),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v17),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v17),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v17),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v17),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v17),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v17),-((unsigned char)v22 == v17)))))))) & 0x8080808080808080;
  if (v9) goto label_1002e5bb0;
  goto label_1002e5bdc;
label_1002e5c44:
  v7 = *v14;
  *v14 = v7 + -1;
  LORelease();
  if (v7 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v5);
  }
label_1002e5db4:
  *(long *)(v12 + 0x40) = *(long *)(v12 + 0x40) + 1;
  v7 = *v8 + 1;
label_1002e5dc8:
  *v8 = v7;
  v13 = (long *)__RINvMsg_NtCs3D23YHuNlAj_7deltadb7storageNtB6_25StorageTransactionContext11alloc_boxedINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB1q_5btree11BTreeNodeIdB2r_NtB6_16StorageAllocatorEECs8hsSsqM5tuH_9delta_app(v12,v16);
  v7 = *(long *)*a0;
  *(long *)*a0 = v7 + -1;
  LORelease();
  if (v7 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(a0);
  }
  *a0 = (long)v13;
label_1002e5e00:
  *(unsigned __int128 *)v20 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle6borrow(a0,v12);
  v8 = SUB168(*(unsigned __int128 *)v20,8);
  if (*(long *)(SUB168(*(unsigned __int128 *)v20,0) + 0x10)) {
    v12 = -1;
    goto label_1002e5e58;
  }
label_1002e5ea8:
  do {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109503b50);
label_1002e5eb4:
    v6 = v23;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("failed to fetch node refcountdelta",0x1d,&v6,0x109503c90,0x109503b68);
label_1002e5ee0:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109503b20);
    v8 = v13;
label_1002e5eec:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109503b80);
label_1002e5ef8:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109503b98);
label_1002e5f04:
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcNodeHandleNtBU_9DirtyKindEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1L_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBW_(v12 + 0x48,1,v12 + 0x68,1);
    v1 = *(long **)(v12 + 0x48);
    v2 = *(unsigned long *)(v12 + 0x50);
    v9 = v2 & v18;
    v7 = *(long *)((long)v1 + v9);
    v10 = CONCAT17(-(v7 < 0),CONCAT16(-((char)((unsigned long)v7 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v7 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v7 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v7 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v7 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v7 >> 8) < '\0'),-((char)v7 < '\0'))))))));
label_1002e5cd0:
    if (!v10) {
      v7 = 8;
      do {
        v9 = v9 + v7 & v2;
        v21 = *(long *)((long)v1 + v9);
        v10 = CONCAT17(-(v21 < 0),CONCAT16(-((char)((unsigned long)v21 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v21 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v21 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v21 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v21 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v21 >> 8) < '\0'),-((char)v21 < '\0'))))))));
        v7 += 8;
      } while (!v10);
    }
    v10 = (v10 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v10 & 0x5555555555555555) << 1;
    v10 = (v10 & 0xcccccccccccccccc) >> 2 | (v10 & 0x3333333333333333) << 2;
    v10 = (v10 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v10 & 0xf0f0f0f0f0f0f0f) << 4;
    v10 = (v10 & 0xff00ff00ff00ff00) >> 8 | (v10 & 0xff00ff00ff00ff) << 8;
    v10 = (v10 & 0xffff0000ffff0000) >> 0x10 | (v10 & 0xffff0000ffff) << 0x10;
    v9 = v9 + ((unsigned long)LZCOUNT(v10 >> 0x20 | v10 << 0x20) >> 3) & v2;
    v10 = ((char *)v1)[v9];
    if ('\0' <= ((char *)v1)[v9]) {
      v7 = *v1;
      v9 = CONCAT17(-(v7 < 0),CONCAT16(-((char)((unsigned long)v7 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v7 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v7 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v7 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v7 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v7 >> 8) < '\0'),-((char)v7 < '\0'))))))));
      v9 = (v9 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v9 & 0x5555555555555555) << 1;
      v9 = (v9 & 0xcccccccccccccccc) >> 2 | (v9 & 0x3333333333333333) << 2;
      v9 = (v9 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v9 & 0xf0f0f0f0f0f0f0f) << 4;
      v9 = (v9 & 0xff00ff00ff00ff00) >> 8 | (v9 & 0xff00ff00ff00ff) << 8;
      v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
      v9 = (unsigned long)LZCOUNT(v9 >> 0x20 | v9 << 0x20) >> 3;
      v10 = ((unsigned char *)v1)[v9];
    }
    ((char *)v1)[v9] = v16;
    ((char *)v1)[(v9 - 8 & v2) + 8] = v16;
    v1[v9 * -2 + -2] = (long)a0;
    v1[v9 * -2 + -1] = dat_106fee0c8;
    *(long *)v19 = *(long *)(v12 + 0x58) - (v10 & 1);
    *(long *)&v19[8] = *(long *)(v12 + 0x60) + 1;
    *(char (*)[16])(v12 + 0x58) = *(unsigned __int128 *)v19;
    *(long *)(v12 + 0x40) = *(long *)(v12 + 0x40) + 1;
    v7 = v14[2];
label_1002e5c3c:
    v13 = v8;
  } while (!v7);
  v12 = 1;
label_1002e5e58:
  *v8 = *v8 + v12;
  return;
}
