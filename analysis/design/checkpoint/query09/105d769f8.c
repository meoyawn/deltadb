// Generated c pseudocode; not original source.
// Address: 0x105d769f8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RNvMsi_NtCs3D23YHuNlAj_7deltadb18history_checkpointINtNtB7_7history15HistorySnapshotNtNtB7_7storage16StorageAllocatorNtB5_22CheckpointWorktreeFileNtB5_23CheckpointScratchBufferE26install_checkpoint_objects(long a0,long *a1) // return-dupe
{
  char v1; // w14 | w15
  long *v2; // x10
  unsigned int v3; // tmp
  long v4; // stack - 0x340 | x22
  char *v5; // stack - 0x190 | x9
  char v6 [16]; // q0 | stack - 0x2d0 | w8 | x1 | x15 | x23 | x24
  unsigned char v7; // stack - 0x2f0 | w8
  char v8; // stack - 0x2b0 | w8
  long v9; // stack - 0x328 | stack - 0x370 | x8 | x9
  char v10 [16]; // q0 | stack - 0x2f0 | stack - 0x360
  unsigned long *v11; // stack - 0x188 | stack - 0x320 | stack - 0x338 | stack - 0x368 | x0 | x10 | x21 | x27 | x28 | x9
  char *v12; // x0
  unsigned long *v13; // stack - 0x320 | stack - 0x338 | stack - 0x368 | x0 | x10 | x21 | x26 | x27 | x28 | x9
  long v14; // x2 | x21
  long v15; // x0 | x22 | x24 | x25 | x8
  long v16; // stack - 0x2d0 | x24 | x25 | x8
  long v17; // stack - 0x2c8 | x23 | x24 | x9
  unsigned long v18; // stack - 0x2f0 | x9
  unsigned long v19; // stack - 0x178 | stack - 0x188 | stack - 0x2a1 | stack - 0x328 | stack - 0x340 | stack - 0x370 | x0 | x10 | x21 | x22 | x8 | x9
  unsigned long v20; // x10 | x11
  long v21; // x12
  unsigned long *v22; // x13 | x14
  int v23; // w14 | w26
  unsigned long *v24; // x13 | x14
  unsigned long v25; // x15
  unsigned long v26; // x16
  unsigned short v27; // w20 | w8
  long v28; // stack - 0x188 | stack - 0x2c8 | x0 | x1 | x19 | x20 | x22 | x24 | x8 | x9
  unsigned long *v29; // x26
  char v30 [16]; // q0 | stack - 0x178 | stack - 0x190 | stack - 0x2a7 | stack - 0x2b0 | stack - 0x2e7 | stack - 0x310 | x1:x0
  long v31; // stack - 0x328 | stack - 0x370 | x8 | x9
  unsigned long *v32; // stack - 0x320 | stack - 0x368 | x10 | x28 | x9
  unsigned int v33; // stack - 0x350 | w8
  unsigned long *v34; // stack - 0x338 | x21 | x27
  long v35; // stack - 0x330 | x8
  unsigned long *v36; // stack - 0x320 | stack - 0x368 | x10 | x28 | x9
  long v37; // stack - 0x318 | x8
  char v38 [15]; // stack - 0x310
  char v39; // stack - 0x2d8 | stack - 0x301
  undefined7 v40; // stack - 0x2d7 | stack - 0x300
  undefined7 v41; // stack - 0x2ef
  char v42; // stack - 0x2e8 | w8
  undefined7 v43; // stack - 0x2e7
  unsigned int v44; // stack - 0x2e0 | stack - 0x350 | w8
  unsigned int v45; // stack - 0x2dc
  char v46; // stack - 0x2d8 | stack - 0x301
  undefined7 v47; // stack - 0x2d7 | stack - 0x300
  unsigned int v48; // stack - 0x2c0 | w15 | w8
  unsigned int v49; // stack - 0x2bc
  undefined7 v50; // stack - 0x2af
  char v51; // stack - 0x2a8 | w8
  undefined6 v52; // stack - 0x2a7
  char v53; // stack - 0x2a1
  undefined7 v54; // stack - 0x2a0
  char v55; // stack - 0x299
  char v56; // stack - 0x298
  undefined7 v57; // stack - 0x297
  char v58; // stack - 0x188 | w8
  undefined7 v59; // stack - 0x187
  unsigned int v60; // stack - 0x180 | w8
  unsigned int v61; // stack - 0x17c
  unsigned int v62; // stack - 0x178
  unsigned int v63; // stack - 0x174
  unsigned long v64; // stack - 0x170
  
  if (a1[2] != 1) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (v11) {
      *v11 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a0);
      v11[1] = 0;
      v5 = (char *)0x1;
      v59 = (undefined7)((unsigned long)v11 >> 8);
      v58 = (char)v11;
      v61 = 0;
      v60 = 1;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB2s_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB3P_10CowHashMapB11_NtNtB15_18history_checkpoint23CheckpointScratchBufferNtNtB15_7storage16StorageAllocatorE4iter0ENCNvMsi_B51_INtB13_15HistorySnapshotB5Q_NtB51_22CheckpointWorktreeFileB4Z_E25install_checkpoint_object0EE9from_iterB15_(&v4,&v5);
      if (v35) {
        v28 = *a1;
        v15 = a1[1];
        v11 = v34;
label_105d76c0c:
        if (*(char *)&v11[1] == '\xff') goto label_105d76d2c;
        v50 = (undefined7)((unsigned long)*v11 >> 8);
        v8 = (char)*v11;
        v30 = *(char (*)[16])((long)v11 + 9);
        v55 = SUB161(v30,0xe);
        v54 = SUB167(v30,7);
        v53 = SUB161(v30,6);
        v52 = SUB166(v30,0);
        v57 = (undefined7)((unsigned long)v11[3] >> 8);
        v56 = (char)v11[3];
        v51 = *(char *)&v11[1];
        v12 = (char *)__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdNtNtB1f_18history_checkpoint23CheckpointScratchBufferNtNtB1f_7storage16StorageAllocatorE7get_mutB1b_EB1f_(a0,&v8);
        if ((!v12) || (*v12)) goto label_105d76c00;
        *(unsigned __int128 *)v6 = *(char (*)[16])&v12[2];
        v48 = *(unsigned int *)&v12[0x12];
        v19 = v4;
        v13 = v34;
        if (v28) {
          v16 = v15;
          v17 = v28;
          while( true ) {
            v14 = v17 + -0x20;
            v21 = *(unsigned short *)(v17 + 0x246) * 0x14UL;
            v20 = 0xffffffffffffffff;
            v24 = (unsigned long *)(v17 + 0x168);
            do {
              if (!v21) {
                v20 = *(unsigned short *)(v17 + 0x246);
                goto label_105d76d18;
              }
              v22 = (unsigned long *)((long)v24 + 0x14);
              v26 = (*(unsigned long *)v6 & 0xff00ff00ff00ff00) >> 8 | (*(unsigned long *)v6 & 0xff00ff00ff00ff) << 8;
              v26 = (v26 & 0xffff0000ffff0000) >> 0x10 | (v26 & 0xffff0000ffff) << 0x10;
              v25 = v26 >> 0x20 | v26 << 0x20;
              v26 = (*v24 & 0xff00ff00ff00ff00) >> 8 | (*v24 & 0xff00ff00ff00ff) << 8;
              v26 = (v26 & 0xffff0000ffff0000) >> 0x10 | (v26 & 0xffff0000ffff) << 0x10;
              v26 = v26 >> 0x20 | v26 << 0x20;
              if (v25 != v26) { // branch-flip
label_105d76cd8:
                v23 = 1;
                if (v25 < v26)
                  v23 = -1;
              }
              else {
                v26 = (*(unsigned long *)&v6[8] & 0xff00ff00ff00ff00) >> 8 | (*(unsigned long *)&v6[8] & 0xff00ff00ff00ff) << 8;
                v26 = (v26 & 0xffff0000ffff0000) >> 0x10 | (v26 & 0xffff0000ffff) << 0x10;
                v25 = v26 >> 0x20 | v26 << 0x20;
                v26 = (v24[1] & 0xff00ff00ff00ff00) >> 8 | (v24[1] & 0xff00ff00ff00ff) << 8;
                v26 = (v26 & 0xffff0000ffff0000) >> 0x10 | (v26 & 0xffff0000ffff) << 0x10;
                v26 = v26 >> 0x20 | v26 << 0x20;
                if (v25 != v26) goto label_105d76cd8;
                v3 = (v48 & 0xff00ff00) >> 8 | (v48 & 0xff00ff) << 8;
                v25 = v3 >> 0x10 | v3 << 0x10;
                v3 = (*(unsigned int *)&v24[2] & 0xff00ff00) >> 8 | (*(unsigned int *)&v24[2] & 0xff00ff) << 8;
                v26 = v3 >> 0x10 | v3 << 0x10;
                if (v25 != v26) goto label_105d76cd8;
                v23 = 0;
              }
              v1 = 0 < v23;
              if (v23 <= -1)
                v1 = '\xff';
              v14 += 0x20;
              v20 += 1;
              v21 -= 0x14;
              v24 = v22;
            } while (v1 == '\x01');
            if (!v1) goto label_105d76bdc;
label_105d76d18:
            if (!v16) break;
            v17 = *(long *)(v17 + v20 * 8 + 0x248);
            v16 -= 1;
          }
        }
        v5 = v6;
        v59 = 0x105ecca;
        v58 = '0';
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v7,0x10943c3ff,&v5);
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v5);
        v28 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(&v7,&v5);
label_105d7718c:
        if (!v19)
          return v28;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v19 << 5,8); // return-dupe
        return v28;
      }
label_105d76d2c:
      if (v4)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v4 << 5,8);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
      if (v11) {
        *v11 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a0 + 0x18);
        v11[1] = 0;
        v5 = (char *)0x1;
        v59 = (undefined7)((unsigned long)v11 >> 8);
        v58 = (char)v11;
        v61 = 0;
        v60 = 1;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB2n_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB3K_10CowHashMapB11_INtB13_16WorktreeSnapshotNtNtB15_7storage16StorageAllocatorNtNtB15_18history_checkpoint22CheckpointWorktreeFileEB5j_E4iter0ENCNvMsi_B5T_INtB13_15HistorySnapshotB5j_B5R_NtB5T_23CheckpointScratchBufferE25install_checkpoint_objects_0EE9from_iterB15_(&v9,&v5);
        v31 = v9;
        v32 = v36;
        if (v37) {
          v11 = v36;
          do {
            if (*(char *)&v11[1] == '\x02') break;
            v41 = (undefined7)((unsigned long)*v11 >> 8);
            v7 = (unsigned char)*v11;
            v30 = *(char (*)[16])((long)v11 + 9);
            v45 = SUB164(v30,0xb);
            v44 = SUB164(v30,7);
            v43 = SUB167(v30,0);
            v47 = (undefined7)((unsigned long)v11[3] >> 8);
            v46 = (char)v11[3];
            v42 = *(char *)&v11[1];
            v15 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtB1d_16WorktreeSnapshotNtNtB1f_7storage16StorageAllocatorNtNtB1f_18history_checkpoint22CheckpointWorktreeFileEB2k_E7get_mutB1b_EB1f_(a0 + 0x18,&v7);
            if (v15) {
              v28 = *(long *)(v15 + 0x158);
              if (*(long *)(v15 + 0x140)) { // branch-flip
                if (v28) goto label_105d771a0;
                v5 = NULL;
                v28 = v15 + 0x140;
              }
              else {
                v5 = (char *)0x1;
                if (!v28)
                  v5 = (char *)0x2;
              }
              v62 = 0;
              v59 = (undefined7)((unsigned long)v28 >> 8);
              v58 = v28;
              v61 = (unsigned int)((unsigned long)(v15 + 0x138) >> 0x20);
              v60 = (unsigned int)(v15 + 0x138);
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB18_18history_checkpoint22CheckpointWorktreeFileEuNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(&v5);
              memcpy(&v8,&v5,0x120);
              __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB2s_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB3P_5BTreeINtB13_5InodeNtNtB15_18history_checkpoint22CheckpointWorktreeFileENtNtB15_7storage16StorageAllocatorE4iter0ENCNvMsi_B4W_INtNtB15_7history15HistorySnapshotB5L_B4U_NtB4W_23CheckpointScratchBufferE25install_checkpoint_objects0_0EE9from_iterB15_(v6,&v8);
              v16 = *(unsigned long *)v6;
              v17 = *(unsigned long *)&v6[8];
              if (CONCAT44(v49,v48)) {
                v14 = CONCAT44(v49,v48) * 0x28;
                v29 = (unsigned long *)(*(unsigned long *)&v6[8] + 9);
                do {
                  if (((char *)v29)[-1] == '\x02') break;
                  v5 = *(char **)((long)v29 + -9);
                  *(char *)&v60 = (char)((unsigned long)*v29 >> 0x38);
                  v59 = (undefined7)*v29;
                  v61 = (unsigned int)((unsigned long)v29[1] >> 0x18);
                  v60._1_3_ = (undefined3)v29[1];
                  v30 = *(char (*)[16])((long)v29 + 0xf);
                  v64 = SUB168(v30,8);
                  v63 = SUB164(v30,4);
                  v62 = SUB164(v30,0);
                  v58 = ((char *)v29)[-1];
                  v30 = __RINvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB6_8FileTreeNtNtB8_7storage16StorageAllocatorNtNtB8_18history_checkpoint22CheckpointWorktreeFileE12update_inodeINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorENCNvMsi_B1z_INtNtB8_7history15HistorySnapshotB10_B1x_NtB1z_23CheckpointScratchBufferE26install_checkpoint_objectss2_0EB8_(v15 + 0x110,&v5,a1);
                  v28 = SUB168(v30,8);
                  if (SUB168(v30,0) == 1) {
                    v19 = v9;
                    v13 = v36;
                    if (v28) goto label_105d770b8;
                  }
                  v29 = &v29[5];
                  v14 -= 0x28;
                } while (v14);
              }
              if (v16)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v16 * 0x28,8);
            }
            v11 = &v11[4];
          } while (v11 != &v36[v37 * 4]);
        }
label_105d77098:
        if (v31) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,v31 << 5,8);
          return 0;
        }
        return 0;
      }
    }
  }
  else {
    v28 = *a1;
    if (!v28) {
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("one object is presentpayload index out of boundshistory delta payload timestamps underflowCreateTimelineV0CreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknowneditable history has unpushed reload delta idshistory with unknown sync status has unpushed reload delta ids",0x15,0x1099399c0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    for (v15 = a1[1]; v15; v15 = v15 + -1) {
      v28 = *(long *)(v28 + 0x248);
    }
    v15 = v28; // branch-flip
    if (*(short *)(v28 + 0x246))
      v27 = 0;
    else {
      do {
        v28 = *(long *)(v15 + 0x160);
        if (!v28) {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930d18); // return-dupe
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("one object is presentpayload index out of boundshistory delta payload timestamps underflowCreateTimelineV0CreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknowneditable history has unpushed reload delta idshistory with unknown sync status has unpushed reload delta ids",0x15,0x1099399c0);
        }
        v27 = *(unsigned short *)(v15 + 0x244);
        v15 = v28;
      } while (*(unsigned short *)(v28 + 0x246) <= v27);
    }
    v15 = v28 + v27 * 0x14UL;
    *(unsigned __int128 *)v10 = *(char (*)[16])(v15 + 0x168);
    v33 = *(unsigned int *)(v15 + 0x178);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (v11) {
      v28 += v27 * 0x20UL;
      *v11 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a0);
      v11[1] = 0;
      v5 = (char *)0x1;
      v59 = (undefined7)((unsigned long)v11 >> 8);
      v58 = (char)v11;
      v61 = 0;
      v60 = 1;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB2s_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB3P_10CowHashMapB11_NtNtB15_18history_checkpoint23CheckpointScratchBufferNtNtB15_7storage16StorageAllocatorE4iter0ENCNvMsi_B51_INtB13_15HistorySnapshotB5Q_NtB51_22CheckpointWorktreeFileB4Z_E25install_checkpoint_object0EE9from_iterB15_(&v4,&v5);
      if (v35) {
        v15 = 0;
        while( true ) {
          v2 = (long *)((long)v34 + v15);
          v30 = *(char (*)[16])((long)v2 + 9);
          v52 = SUB166(v30,9);
          v51 = SUB161(v30,8);
          v50 = SUB167(v30,1);
          v8 = SUB161(v30,0);
          v19 = v2[3];
          v54 = (undefined7)(v19 >> 8);
          v53 = (char)v19;
          if (*(char *)&v2[1] == '\xff') break;
          v61 = SUB164(v30,0xb);
          v60 = SUB164(v30,7);
          v59 = SUB167(v30,0);
          v63 = (unsigned int)(v19 >> 0x20);
          v62 = (unsigned int)v19;
          v5 = (char *)*v2;
          v58 = *(char *)&v2[1];
          v19 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdNtNtB1f_18history_checkpoint23CheckpointScratchBufferNtNtB1f_7storage16StorageAllocatorE7get_mutB1b_EB1f_(a0,&v5);
          if (v19) {
            v43 = SUB167(*(unsigned __int128 *)v10,9);
            v42 = SUB161(*(unsigned __int128 *)v10,8);
            v41 = SUB167(*(unsigned __int128 *)v10,1);
            v7 = SUB161(*(unsigned __int128 *)v10,0);
            v44 = v33;
            __RNvMs6_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_23CheckpointScratchBuffer25install_checkpoint_object(v6,v19,&v7,v28);
            if (v6[0] & 1) {
              v28 = *(unsigned long *)&v6[8];
              v19 = v4;
              v13 = v34;
              goto label_105d7718c;
            }
          }
          if (v35 * 0x20 + -0x20 == v15) break;
          v15 += 0x20;
        }
      }
      if (v4)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v4 << 5,8);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
      if (v11) {
        *v11 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a0 + 0x18);
        v11[1] = 0;
        v5 = (char *)0x1;
        v59 = (undefined7)((unsigned long)v11 >> 8);
        v58 = (char)v11;
        v61 = 0;
        v60 = 1;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB2n_7sources7from_fn6FromFnNCNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB3K_10CowHashMapB11_INtB13_16WorktreeSnapshotNtNtB15_7storage16StorageAllocatorNtNtB15_18history_checkpoint22CheckpointWorktreeFileEB5j_E4iter0ENCNvMsi_B5T_INtB13_15HistorySnapshotB5j_B5R_NtB5T_23CheckpointScratchBufferE25install_checkpoint_objects_0EE9from_iterB15_(&v9,&v5);
        v31 = v9;
        v32 = v36;
        if (v37) {
          v11 = v36;
          do {
            while( true ) {
              v18 = *v11;
              v12 = (char *)&v11[1];
              v30 = *(char (*)[16])((long)v11 + 9);
              v38._0_15_ = SUB1615(v30,0);
              v40 = (undefined7)((unsigned long)v11[3] >> 8);
              v39 = (char)v11[3];
              if (*v12 == '\x02') goto label_105d77098;
              v11 = &v11[4];
              v41 = (undefined7)((unsigned long)v18 >> 8);
              v7 = v18;
              v45 = SUB164(v30,0xb);
              v44 = SUB164(v30,7);
              v43 = SUB167(v30,0);
              v42 = *v12;
              v46 = v39;
              v47 = v40;
              v15 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtB1d_16WorktreeSnapshotNtNtB1f_7storage16StorageAllocatorNtNtB1f_18history_checkpoint22CheckpointWorktreeFileEB2k_E7get_mutB1b_EB1f_(a0 + 0x18,&v7);
              if (!v15) break;
              v19 = *(long *)(v15 + 0x158);
              if (*(long *)(v15 + 0x140)) { // branch-flip
                if (v19) goto label_105d771a0;
                v5 = NULL;
                v19 = v15 + 0x140;
              }
              else {
                v5 = (char *)0x1;
                if (!v19)
                  v5 = (char *)0x2;
              }
              v62 = 0;
              v59 = (undefined7)(v19 >> 8);
              v58 = v19;
              v61 = (unsigned int)((unsigned long)(v15 + 0x138) >> 0x20);
              v60 = (unsigned int)(v15 + 0x138);
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB18_18history_checkpoint22CheckpointWorktreeFileEuNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(&v5);
              memcpy(&v8,&v5,0x120);
              __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB2s_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB3P_5BTreeINtB13_5InodeNtNtB15_18history_checkpoint22CheckpointWorktreeFileENtNtB15_7storage16StorageAllocatorE4iter0ENCNvMsi_B4W_INtNtB15_7history15HistorySnapshotB5L_B4U_NtB4W_23CheckpointScratchBufferE25install_checkpoint_objects0_0EE9from_iterB15_(v6,&v8);
              v17 = *(unsigned long *)&v6[8];
              v16 = *(unsigned long *)v6;
              if (CONCAT44(v49,v48)) {
                v19 = CONCAT44(v49,v48) * 0x28;
                v13 = (unsigned long *)(*(unsigned long *)&v6[8] + 9);
                do {
                  if (((char *)v13)[-1] == '\x02') break;
                  v5 = *(char **)((long)v13 + -9);
                  *(char *)&v60 = (char)((unsigned long)*v13 >> 0x38);
                  v59 = (undefined7)*v13;
                  v61 = (unsigned int)((unsigned long)v13[1] >> 0x18);
                  v60._1_3_ = (undefined3)v13[1];
                  v30 = *(char (*)[16])((long)v13 + 0xf);
                  v64 = SUB168(v30,8);
                  v63 = SUB164(v30,4);
                  v62 = SUB164(v30,0);
                  v58 = ((char *)v13)[-1];
                  __RINvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB6_8FileTreeNtNtB8_7storage16StorageAllocatorNtNtB8_18history_checkpoint22CheckpointWorktreeFileE12update_inodeINtNtCs8Mbv00yxnRz_4core6result6ResultbNtCs6SvTSpOxgPN_6anyhow5ErrorENCNvMsi_B1z_INtNtB8_7history15HistorySnapshotB10_B1x_NtB1z_23CheckpointScratchBufferE25install_checkpoint_objects1_0EB8_(&v8,v15 + 0x110,&v5,v10,v28);
                  if (v8 == '\x01') {
                    v28 = CONCAT17(v53,CONCAT61(v52,v51));
                    v8 = '\x01';
                    v19 = v9;
                    v13 = v36;
                    goto label_105d770b8;
                  }
                  v13 = &v13[5];
                  v19 -= 0x28;
                } while (v19);
              }
              if (v16)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v16 * 0x28,8);
              if (v11 == &v36[v37 * 4]) goto label_105d77098;
            }
          } while (v11 != &v36[v37 * 4]);
        }
        goto label_105d77098;
      }
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
label_105d771a0:
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt((char *)0x1091c1f18,0x5b,0x10992fd68);
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930d18);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("one object is presentpayload index out of boundshistory delta payload timestamps underflowCreateTimelineV0CreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknowneditable history has unpushed reload delta idshistory with unknown sync status has unpushed reload delta ids",0x15,0x1099399c0);
label_105d76bdc:
  v30 = *(char (*)[16])&v12[2];
  v59 = SUB167(v30,9);
  v58 = SUB161(v30,8);
  v5 = SUB168(v30,0);
  v60 = *(unsigned int *)&v12[0x12];
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_23CheckpointScratchBuffer25install_checkpoint_object(&v7,v12,&v5,v14);
  if (v7 & 1) {
    v28 = CONCAT71(v43,v42);
    goto label_105d7718c;
  }
label_105d76c00:
  v11 = &v11[4];
  if (v11 == &v34[v35 * 4]) goto label_105d76d2c;
  goto label_105d76c0c;
label_105d770b8:
  if (v16)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v16 * 0x28,8);
  if (!v19)
    return v28;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v19 << 5,8);
  return v28;
}
