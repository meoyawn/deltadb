// Generated c pseudocode; not original source.
// Address: 0x105d12b30; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RINvNtCs3D23YHuNlAj_7deltadb7history30validate_history_delta_batchesINtNtNtCs8Mbv00yxnRz_4core5slice4iter4IterNtB2_17HistoryDeltaBatchEEB4_(long a0,long a1) // early-return
{
  unsigned int *v1; // tmp
  unsigned long *v2; // tmp
  long v3; // x11
  long v4; // x12
  unsigned long *v5; // tmp
  unsigned long *v6; // tmp
  char v7; // w13
  long *v8; // x9
  long *v9; // x11 | x8
  unsigned long v10; // stack - 0xf0 | x20 | x8 | x9
  char v11 [9]; // stack - 0x69
  char v12 [31]; // stack - 0x88
  char v13; // stack - 0xa0 | w10
  char v14 [24]; // stack - 0xd8
  int v15; // w0 | w8
  long *v16; // stack - 0xe8 | x0 | x10 | x20 | x23 | x8
  char *v17; // x0
  long v18; // stack - 0xf8 | x0 | x21 | x8
  unsigned long v19; // x0 | x1 | x19
  unsigned int v20; // w8 | w9
  unsigned long v21; // d0 | stack - 0xc0 | x10 | x11 | x12 | x2 | x8 | x9
  long v22; // x12 | x24 | x28 | x8 | x9
  long *v23; // x8
  unsigned long *v24; // x10 | x8
  unsigned long v25; // x12 | x13 | x9
  long v26; // x11 | x25 | x8
  unsigned long v27; // stack - 0xe0 | x19 | x21
  unsigned int *v28; // x20
  unsigned int *v29; // x20
  long *v30; // x10 | x23
  unsigned long v31; // x26 | x9
  long v32; // x19 | x27
  long v33; // x28 | x8 | x9
  char v34 [16]; // q0 | stack - 0xa0
  long *v35; // stack - 0xe8 | x0 | x20 | x8
  unsigned long v36; // stack - 0xe0 | x19 | x8
  char v37; // stack - 0xc0 | w9
  undefined7 v38; // stack - 0xbf
  char v39; // stack - 0xb8
  unsigned int v40; // stack - 0xb7
  unsigned int v41; // stack - 0xb3
  int v42; // stack - 0xaf | w13
  undefined7 v43; // stack - 0x9f
  char v44; // stack - 0x98
  unsigned int v45; // stack - 0x97
  unsigned int v46; // stack - 0x93
  int v47; // stack - 0x8f | w14
  
  if (!(a1 - a0))
    return 0;
  v21 = (unsigned long)(a1 - a0) >> 5;
  v27 = v21 * -0x5555555555555550;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v27,8);
  if (v16) { // branch-flip
    v27 = 0;
    v35 = v16;
    v36 = 0;
    v10 = v21 * -0x5555555555555555;
    do {
      v32 = *(long *)(a0 + 0x10);
      if (!v32) {
        v17 = "history deltas must contain at least one payloada worktree merge must be the only payload in its batchworktree text merge identity copies must have equal-length rangesworktree text merges must be sorted and deduplicated by inodeworktree merge batch parent must equal its encoded target parentsetting a worktree git version requires a physical HEAD commitinternal error: entered unreachable codefailed to decode history version idsassertion failed: len <= isize::MAX as usizemissing required field: parent_timeline_idmissing required field: parent_versionmissing required field: application_metadatamissing required field: created_at_msmissing required field: oid";
        v19 = 0x30;
label_105d12e68:
        v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(v17,v19);
        goto label_105d12e6c;
      }
      v18 = a0 + 0x60;
      v30 = *(long **)(a0 + 8);
      v33 = v32 * 0x110;
      v22 = v33;
      v16 = v30;
      do {
        if (!v22) goto label_105d12c10;
        v26 = *v16;
        v16 = &v16[0x22];
        v22 -= 0x110;
      } while (v26 < 0);
      if (v32 != 1) {
        v17 = "a worktree merge must be the only payload in its batchworktree text merge identity copies must have equal-length rangesworktree text merges must be sorted and deduplicated by inodeworktree merge batch parent must equal its encoded target parentsetting a worktree git version requires a physical HEAD commitinternal error: entered unreachable codefailed to decode history version idsassertion failed: len <= isize::MAX as usizemissing required field: parent_timeline_idmissing required field: parent_versionmissing required field: application_metadatamissing required field: created_at_msmissing required field: oid";
        v19 = 0x36;
        goto label_105d12e68;
      }
label_105d12c10:
      v16 = &v30[-5];
      v22 = v33;
      do {
        v23 = v16;
        if (!v22) goto label_105d12dfc;
        v16 = &v23[0x22];
        v22 -= 0x110;
      } while (v23[5] < 0);
      v21 = *(unsigned long *)(a0 + 0x40);
      v8 = (long *)*(long *)(a0 + 0x38);
      if (*(unsigned long *)(a0 + 0x58) <= 1) {
        v21 = *(unsigned long *)(a0 + 0x58);
        v8 = (long *)(a0 + 0x38);
      }
      v25 = v23[0x23];
      v9 = (long *)*v16;
      if ((unsigned long)v23[0x26] <= 1) {
        v25 = v23[0x26];
        v9 = v16;
      }
      if (v21 != v25) {
label_105d12ef0:
        v17 = "worktree merge batch parent must equal its encoded target parentsetting a worktree git version requires a physical HEAD commitinternal error: entered unreachable codefailed to decode history version idsassertion failed: len <= isize::MAX as usizemissing required field: parent_timeline_idmissing required field: parent_versionmissing required field: application_metadatamissing required field: created_at_msmissing required field: oid";
        v19 = 0x40;
        goto label_105d12e68;
      }
      if (v21) {
        v22 = 0;
        do {
          if ((*(long *)((long)v8 + v22) != *(long *)((long)v9 + v22)) || (v7 = ((char *)v8)[v22 + 8], v7 != ((char *)v9)[v22 + 8])) goto label_105d12ef0;
          if (v7) { // branch-flip
            if (*(long *)((long)v8 + v22 + 0x11) != *(long *)((long)v9 + v22 + 0x11) || *(long *)((long)v8 + v22 + 9) != *(long *)((long)v9 + v22 + 9)) goto label_105d12ef0;
          }
          else if ((*(long *)((long)v8 + v22 + 9) != *(long *)((long)v9 + v22 + 9) || *(long *)((long)v8 + v22 + 0x11) != *(long *)((long)v9 + v22 + 0x11)) || *(int *)((long)v8 + v22 + 0x19) != *(int *)((long)v9 + v22 + 0x19)) goto label_105d12ef0;
          v22 += 0x20;
          v21 -= 1;
        } while (v21);
      }
      v22 = v23[6];
      v26 = v23[7];
      v31 = 1;
      v28 = (unsigned int *)(v22 + 0xb0);
label_105d12d1c:
      while (v31 = v31 + -1, 2 <= (unsigned long)(v26 + v31)) {
        v21 = *(unsigned long *)&v28[-0x20];
        v25 = *(unsigned long *)&v28[-8];
        v20 = v25 < v21;
        if (v21 < v25)
          v20 = 0xffffffff;
        if (v21 == v25) {
          v20 = (unsigned int)*(unsigned char *)&v28[-0x1e] - (unsigned int)*(unsigned char *)&v28[-6];
          if (!(v20 & 0xff)) {
            v21 = 0x10;
            if (!(*(unsigned char *)&v28[-0x1e]))
              v21 = 0x14;
            v15 = memcmp((void *)((long)v28 + -0x77),(void *)((long)v28 + -0x17),v21);
            v20 = 0 < v15;
            if (v15 <= -1)
              v20 = 0xffffffff;
          }
        }
        if (!(v20 & 0xff)) goto label_105d12d88;
        v28 = &v28[0x18];
        if (!(v20 >> 7 & 1)) goto label_105d12eb8;
      }
      if (v26) {
        v26 = v22 + v26 * 0x60;
        do {
          v24 = *(unsigned long **)(v22 + 0x20);
          v16 = (long *)(v22 + 0x28);
          v22 += 0x60;
          v31 = *v16 << 5;
          while (v31) {
            v21 = *v24;
            v5 = &v24[1];
            v2 = &v24[2];
            v6 = &v24[3];
            v24 = &v24[4];
            v3 = 0;
            if (v21 <= *v5)
              v3 = *v5 - v21;
            v4 = 0;
            if (*v2 <= *v6)
              v4 = *v6 - *v2;
            v31 -= 0x20;
            if (v3 != v4) {
              v17 = "worktree text merge identity copies must have equal-length rangesworktree text merges must be sorted and deduplicated by inodeworktree merge batch parent must equal its encoded target parentsetting a worktree git version requires a physical HEAD commitinternal error: entered unreachable codefailed to decode history version idsassertion failed: len <= isize::MAX as usizemissing required field: parent_timeline_idmissing required field: parent_versionmissing required field: application_metadatamissing required field: created_at_msmissing required field: oid";
              v19 = 0x41;
              goto label_105d12e68;
            }
          }
        } while (v22 != v26);
      }
label_105d12dfc:
      v24 = (unsigned long *)&v30[7];
      do {
        if (v24[-7] == 0x8000000000000014) {
          v21 = *v24;
          if (v24[-2] <= 1)
            v21 = v24[-2];
          if (!v21) {
            v17 = "setting a worktree git version requires a physical HEAD commitinternal error: entered unreachable codefailed to decode history version idsassertion failed: len <= isize::MAX as usizemissing required field: parent_timeline_idmissing required field: parent_versionmissing required field: application_metadatamissing required field: created_at_msmissing required field: oid";
            v19 = 0x3e;
            goto label_105d12e68;
          }
        }
        v24 = &v24[0x22];
        v33 -= 0x110;
      } while (v33);
      v21 = *(unsigned long *)(a0 + 0x18);
      if (v21 < (unsigned long)(v32 - 1U)) {
        v43 = (undefined7)((unsigned long)(a0 + 0x18) >> 8);
        v13 = a0 + 0x18;
        v46 &= 0xff000000;
        v45 = 0x105d825;
        v44 = 0x90;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x109360770,&v13);
        v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v14);
        goto label_105d12e6c;
      }
      if (v27 == v10)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEE8grow_oneCs3D23YHuNlAj_7deltadb(&v10);
      v35[v27 * 2] = a0;
      (&v35[v27 * 2])[1] = v21 - (v32 - 1U);
      v27 += 1;
      a0 = v18;
      v36 = v27;
    } while (v18 != a1);
    v43 = (undefined7)((unsigned long)v11 >> 8);
    v13 = (char)v11;
    if (v27 <= 1) goto label_105d12edc;
    v16 = v35;
    if (v27 <= 0x14) {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTRNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchyENCINvMB8_SB1m_20sort_unstable_by_keyTNtNtB1s_5delta7ActorIdyyENCINvB1q_30validate_history_delta_batchesINtNtB8_4iter4IterB1o_EE0E0EB1s_(v35,v27,1,&v13);
      goto label_105d12edc;
    }
  }
  else {
    v16 = (long *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v27);
  }
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortTRNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchyENCINvMB6_SBT_20sort_unstable_by_keyTNtNtBZ_5delta7ActorIdyyENCINvBX_30validate_history_delta_batchesINtNtB6_4iter4IterBV_EE0E0EBZ_(v16,v27,&v13);
label_105d12edc:
  if (2 <= v36) {
    v27 = v36 + 1;
    v16 = v35;
    do {
      v18 = *v16;
      v32 = v16[2];
      v21 = *(unsigned long *)(v18 + 0x20);
      v38 = (undefined7)(v21 >> 8);
      v37 = v21;
      v40 = (unsigned int)((unsigned long)*(unsigned long *)(v18 + 0x28) >> 8);
      v39 = (char)*(unsigned long *)(v18 + 0x28);
      v42 = (unsigned long)*(unsigned long *)(v18 + 0x2d) >> 0x20;
      v41 = (unsigned int)*(unsigned long *)(v18 + 0x2d);
      v34 = *(char (*)[16])(v32 + 0x20);
      v45 = SUB164(v34,9);
      v44 = SUB161(v34,8);
      v43 = SUB167(v34,1);
      v13 = SUB161(v34,0);
      v47 = (unsigned long)*(unsigned long *)(v32 + 0x2d) >> 0x20;
      v46 = (unsigned int)*(unsigned long *)(v32 + 0x2d);
      if (v37 == v13) {
        if (v21 & 1) { // branch-flip
          if (CONCAT44(v41,v40) == CONCAT44(v46,v45) && CONCAT17(v39,v38) == SUB168(v34,1)) {
label_105d12f9c:
            if (((unsigned long)v16[3] <= *(unsigned long *)(v18 + 0x18)) && (!(__RNvXs3f_NtCs3D23YHuNlAj_7deltadb7historyNtB6_17HistoryDeltaBatchNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v18,v32) & 1))) {
              v43 = (undefined7)((unsigned long)(v32 + 0x18) >> 8);
              v13 = v32 + 0x18;
              v46 &= 0xff000000;
              v45 = 0x105d825;
              v44 = 0x90;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v12,0x10936074c,&v13);
              v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v12);
              goto label_105d12e6c;
            }
          }
        }
        else if ((CONCAT17(v39,v38) == SUB168(v34,1) && CONCAT44(v41,v40) == CONCAT44(v46,v45)) && v42 == v47) goto label_105d12f9c;
      }
      v27 -= 1;
      v16 = &v16[2];
    } while (3 <= v27);
  }
  v19 = 0;
label_105d12e6c:
  if (v10)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v10 << 4,8);
  return v19;
label_105d12d88:
  v1 = &v28[-0x18];
  v29 = &v28[0x18];
  v20 = *v28;
  v28 = v29;
  if (v20 <= *v1) {
label_105d12eb8:
    v17 = "worktree text merges must be sorted and deduplicated by inodeworktree merge batch parent must equal its encoded target parentsetting a worktree git version requires a physical HEAD commitinternal error: entered unreachable codefailed to decode history version idsassertion failed: len <= isize::MAX as usizemissing required field: parent_timeline_idmissing required field: parent_versionmissing required field: application_metadatamissing required field: created_at_msmissing required field: oid";
    v19 = 0x3d;
    goto label_105d12e68;
  }
  goto label_105d12d1c;
}
