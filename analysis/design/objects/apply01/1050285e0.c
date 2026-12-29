// Generated c pseudocode; not original source.
// Address: 0x1050285e0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs11_NtCs3D23YHuNlAj_7deltadb7historyINtB6_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB6_12WorktreeFileE16apply_create_mapCsd3o7nXBhynO_6thread(long *a0,long *a1) // return-dupe
{
  unsigned int v1; // s0 | w10 | w20
  unsigned long *v2; // x11 | x24
  unsigned long v3; // x10
  unsigned int v4; // w9
  unsigned char v5; // w25
  unsigned char v6; // w0 | w14 | w15
  unsigned int v7; // w8
  undefined5 v8; // d0 | stack - 0x90 | x19
  long *v9; // d0 | stack - 0x90 | x19
  unsigned long v10; // stack - 0x88 | x20
  char (*v11)[16]; // stack - 0x80 | x0 | x24 | x9
  char (*v12)[16]; // stack - 0x98 | x0 | x10 | x8 | x9
  char (*v13)[16]; // x0 | x24
  long *v14; // x22 | x8
  long *v15; // d0 | stack - 0x90 | x16 | x19 | x22 | x8 | x9
  long *v16; // x8
  unsigned int v17; // w10 | w11 | w21 | w9
  unsigned char *v18; // x9
  unsigned long v19; // x10 | x12
  long v20; // d1 | x12
  long v21; // q0 | x10 | x12 | x9
  long v22; // q1 | x13
  long *v23; // x14 | x16 | x22 | x8 | x9
  unsigned long v24; // stack - 0x88 | x20
  unsigned long v25; // x21
  long v26; // x23
  unsigned long *v27; // x11 | x24
  unsigned int v28; // w26
  char v29 [16]; // d0 | q0
  char v30 [16]; // d0 | q0
  char v31; // h0
  char v32; // s0
  char v33; // s0
  char (*v34)[16]; // stack - 0x98 | x0 | x10 | x8 | x9
  void *v35; // stack - 0x78
  unsigned long *v36; // stack - 0x70 | x9
  void *v37; // stack - 0x68
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v12 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1e0,8);
  if (v12) { // branch-flip
    *(unsigned long *)&v29[8] = 1;
    *(unsigned long *)v29 = 1;
    *v12 = *(unsigned __int128 *)v29;
    *(unsigned long *)v12[1] = 1;
    *(unsigned long *)&v12[0x1d][8] = 0;
    v18 = (unsigned char *)&a1[1];
    v5 = *v18;
    v34 = v12;
    if (v5 != 2) { // branch-flip
      v17 = ((unsigned int *)a1)[1] ^ ((unsigned int)(*(int *)a1 * 0x27220a95) >> 0x1b | *(int *)a1 * -0x1bbead60);
      v17 = (unsigned int)v5 ^ (v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60);
      v17 = v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60;
      if (v5 & 1) { // branch-flip
        v17 = *(unsigned int *)((long)a1 + 9) ^ (v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60);
        v21 = 0xd;
        v20 = 9;
        v22 = 5;
      }
      else {
        v17 = (v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60) ^ 0x14;
        v17 = v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60;
        v17 = *(unsigned int *)((long)a1 + 9) ^ (v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60);
        v17 = *(unsigned int *)((long)a1 + 0xd) ^ (v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60);
        v21 = 0x11;
        v20 = 0xd;
        v22 = 9;
      }
      v17 = *(unsigned int *)&v18[v22] ^ (v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60);
      v17 = *(unsigned int *)&v18[v20] ^ (v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60);
      v17 = *(unsigned int *)&v18[v21] ^ (v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60);
    }
    else {
      v17 = *(unsigned int *)((long)a1 + 9) ^ 0xab13c2e7;
      v17 = *(unsigned int *)((long)a1 + 0xd) ^ (v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60);
      v17 = *(unsigned int *)((long)a1 + 0x11) ^ (v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60);
      v17 = *(unsigned int *)((long)a1 + 0x15) ^ (v17 * 0x27220a95 >> 0x1b | v17 * -0x1bbead60);
    }
    v17 *= 0x27220a95;
    v25 = v17;
    a0 = (long *)__RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtB15_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1G_9MapValuesNtB5_12ArcAllocatorEB3r_EEINtB5_4NodeB12_E8make_mutCsd3o7nXBhynO_6thread(&a0[2]);
    v28 = 0;
    v26 = 0;
    while (!*a0) {
      v7 = 1 << (unsigned long)(v17 >> (unsigned long)(v28 & 0x1f) & 0x1f);
      v4 = *(unsigned int *)&a0[0x22];
      v1 = v4 & v7 - 1;
      v31 = POPCOUNT((char)(v1 >> 8));
      v32 = POPCOUNT((char)(v1 >> 0x10));
      v33 = POPCOUNT((char)(v1 >> 0x18));
      v8 = CONCAT41(CONCAT13(v33,CONCAT12(v32,CONCAT11(v31,POPCOUNT((char)v1)))) >> 8,POPCOUNT((char)v1) + v31 + v32 + v33);
      v15 = (long *)(unsigned long)v8;
      if (!(v4 & v7)) {
        *(unsigned int *)&a0[0x22] = v4 | v7;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v13 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8);
        if (v13) { // branch-flip
          *(unsigned long *)&v30[8] = 1;
          *(unsigned long *)v30 = 1;
          *v13 = *(unsigned __int128 *)v30;
          *(unsigned long *)v13[1] = 1;
          *(unsigned long *)&v13[0xd][8] = 0;
          v1 = *(unsigned int *)&a0[1];
          v24 = v1;
          v9 = v15;
          if ((unsigned int)v8 <= v1) {
            if (v1 == 0x20) {
              v11 = v13;
              __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueassertion failed: len > 0assertion failed: old_right_len + count <= CAPACITYassertion failed: old_left_len >= countinternal error: entered unreachable codeassertion failed: old_left_len + count <= CAPACITYassertion failed: old_right_len >= countassertion failed: existing.is_none()internal error: entered unreachable code: a rendezvous task was polled after its receiver was consumedinternal error: entered unreachable code: a rendezvous task was detached after its receiver was consumedinternal error: entered unreachable code: empty internal nodeunknownpush_rejectedcheckpoint_would_orphan_local_deltasassertion failed: idx < CAPACITYassertion failed: edge.height == self.height - 1TryMaybeDone polled after value takenReady polled after completionTimelineIdHistoryVersionScratchFileIdworktree_idHistoryIdDeltaFieldDeltaBatchIdWorktreeIdassertion failed: prevStubTimelineMismatchErrorbase_history_idobserved_history_idobserved_timeline_idinconsistent in dropTask::poll: downcast type mismatch",0x2b,&v11,0x1098a9160,s_1098a92c0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            memmove(&a0[(long)v15 + 3],&a0[(long)v15 + 2],(v24 - (long)v15) * 8);
            a0[(long)v15 + 2] = (long)v13;
            *(unsigned int *)&a0[1] = v1 + 1;
            goto label_105028738;
          }
        }
        else {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x128);
        }
        v11 = (char (*)[16])&v9;
        v35 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v36 = &v10;
        v37 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v10 = v24;
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10940d7f2,&v11,0x1098b57d8);
        a1 = v15;
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1e0); // return-dupe
        __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBT_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1c_9MapValuesNtNtB7_9allocator12ArcAllocatorEB2I_E15split_leaf_nodeB1e_(a0,a1,v34,v25,v26); // tail-call
        return;
      }
label_105028738:
      a0 = (long *)__RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtB15_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1G_9MapValuesNtB5_12ArcAllocatorEB3r_EEINtB5_4NodeB12_E8make_mutCsd3o7nXBhynO_6thread(&a0[(long)v15 + 2]);
      v26 += 1;
      v28 += 5;
    }
    if (*a0 != 1) {
      v15 = (long *)a0[2];
      v26 = a0[3];
      if (v26) {
        v21 = v26 * 0x30;
        if (v5 & 1) { // branch-flip
          v23 = v15;
          do {
            v6 = *(unsigned char *)&v23[1];
            if (((v5 == 2) == (v6 == 2)) && (((v6 == 2 || (v6 == (v5 & 1) && *v23 == *a1)) && (*(long *)((long)v23 + 0x11) == *(long *)((long)a1 + 0x11) && *(long *)((long)v23 + 9) == *(long *)((long)a1 + 9))))) goto label_105028a98;
            v23 = &v23[6];
            v21 -= 0x30;
          } while (v21);
        }
        else {
          v23 = (long *)((long)v15 + 9);
          do {
            v6 = ((unsigned char *)v23)[-1];
            if ((v5 == 2) == (v6 == 2)) {
              if (v6 != 2) { // branch-flip
                if ((v6 == (v5 & 1) && *(long *)((long)v23 + -9) == *a1) && ((*v23 == *(long *)((long)a1 + 9) && v23[1] == *(long *)((long)a1 + 0x11)) && *(int *)&v23[2] == *(int *)((long)a1 + 0x19))) {
label_105028a94:
                  v23 = (long *)((long)v23 + -9);
                  goto label_105028a98;
                }
              }
              else if (v23[1] == *(long *)((long)a1 + 0x11) && *v23 == *(long *)((long)a1 + 9)) goto label_105028a94;
            }
            v23 = &v23[6];
            v21 -= 0x30;
          } while (v21);
        }
      }
      goto label_105028ab8;
    }
    v14 = &a0[1];
    v19 = a0[0x19];
    v27 = (unsigned long *)&a0[2];
    v15 = v14;
    if (5 <= v19)
      v15 = (long *)*v14;
    v21 = 200;
    v2 = (unsigned long *)&a0[0x19];
    if (5 <= v19) {
      v21 = 0x10;
      v2 = v27;
    }
    if (*(long *)((long)a0 + v21)) {
      v21 = *(long *)((long)a0 + v21) * 0x30;
      if (v5 & 1) { // branch-flip
        v23 = v15;
        do {
          v6 = *(unsigned char *)&v23[1];
          if (((v5 == 2) == (v6 == 2)) && (((v6 == 2 || (v6 == (v5 & 1) && *v23 == *a1)) && (*(long *)((long)v23 + 0x11) == *(long *)((long)a1 + 0x11) && *(long *)((long)v23 + 9) == *(long *)((long)a1 + 9))))) goto label_105028a98;
          v23 = &v23[6];
          v21 -= 0x30;
        } while (v21);
      }
      else {
        v23 = (long *)((long)v15 + 9);
        do {
          v6 = ((unsigned char *)v23)[-1];
          if ((v5 == 2) == (v6 == 2)) {
            if (v6 != 2) { // branch-flip
              if ((v6 == (v5 & 1) && *(long *)((long)v23 + -9) == *a1) && ((*v23 == *(long *)((long)a1 + 9) && v23[1] == *(long *)((long)a1 + 0x11)) && *(int *)&v23[2] == *(int *)((long)a1 + 0x19))) {
label_1050289b0:
                v23 = (long *)((long)v23 + -9);
                goto label_105028a98;
              }
            }
            else if (v23[1] == *(long *)((long)a1 + 0x11) && *v23 == *(long *)((long)a1 + 9)) goto label_1050289b0;
          }
          v23 = &v23[6];
          v21 -= 0x30;
        } while (v21);
      }
    }
    if ((v19 <= 4) || (*v27 <= 0x1f)) {
      if (5 <= v19) { // branch-flip
        v3 = v19;
        v19 = *v27;
      }
      else {
        v3 = 4;
      }
      if (v19 != v3) // branch-flip
        v27 = v2;
      else {
        __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBN_5btree11BTreeNodeIdEj4_E21reserve_one_uncheckedCsd3o7nXBhynO_6thread(v14);
        v15 = *v14;
        v19 = *v27;
      }
      v15 = (long *)((long)v15 + v19 * 0x30);
      v21 = a1[1];
      v20 = a1[2];
      v22 = a1[3];
      *v15 = *a1;
      v15[1] = v21;
      v15[2] = v20;
      v15[3] = v22;
      v15[4] = (long)v12;
      *(unsigned int *)&v15[5] = v17;
      *v27 = *v27 + 1;
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1e0);
  }
  __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBT_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1c_9MapValuesNtNtB7_9allocator12ArcAllocatorEB2I_E15split_leaf_nodeB1e_(a0,a1,v34,v25,v26);
  return;
label_105028a98:
  v23[4] = (long)v12;
  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("assertion failed: existing.is_none()internal error: entered unreachable code: a rendezvous task was polled after its receiver was consumedinternal error: entered unreachable code: a rendezvous task was detached after its receiver was consumedinternal error: entered unreachable code: empty internal nodeunknownpush_rejectedcheckpoint_would_orphan_local_deltasassertion failed: idx < CAPACITYassertion failed: edge.height == self.height - 1TryMaybeDone polled after value takenReady polled after completionTimelineIdHistoryVersionScratchFileIdworktree_idHistoryIdDeltaFieldDeltaBatchIdWorktreeIdassertion failed: prevStubTimelineMismatchErrorbase_history_idobserved_history_idobserved_timeline_idinconsistent in dropTask::poll: downcast type mismatch",0x24,0x1098a9248);
  v15 = v16;
label_105028ab8:
  if (v26 == a0[1]) {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(&a0[1]);
    v15 = (long *)a0[2];
  }
  v21 = a1[1];
  v20 = a1[2];
  v22 = a1[3];
  v15 = &v15[v26 * 6];
  *v15 = *a1;
  v15[1] = v21;
  v15[2] = v20;
  v15[3] = v22;
  v15[4] = (long)v12;
  *(unsigned int *)&v15[5] = v17;
  a0[3] = v26 + 1;
  return;
}
