// Generated c pseudocode; not original source.
// Address: 0x105d52480; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs11_NtCs3D23YHuNlAj_7deltadb7historyINtB6_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB6_12WorktreeFileE21apply_create_registerB8_(long a0,char (*a1)[16],unsigned long *a2) // return-dupe x4
{
  unsigned int v1; // s0 | w10 | w19
  unsigned long v2; // x9
  long v3; // x0
  unsigned int v4; // w9
  unsigned char v5; // w24
  unsigned char v6; // w15 | w17
  unsigned int v7; // w8
  undefined5 v8; // tmp
  unsigned long *v9; // x12 | x23
  char v10 [16]; // q0 | q1 | stack - 0x100
  unsigned long v11; // d0 | stack - 0x78 | x28
  char (*v12 [2])[16]; // stack - 0x128 | stack - 0x70 | x1 | x19 | x3 | x8
  char (*v13)[16]; // d0 | stack - 0xe0 | x0 | x23 | x9
  char v14 [16]; // d0 | q0 | q3 | stack - 0x118 | stack - 0x120
  long *v15; // x0 | x10 | x19 | x21 | x8
  char (*v16)[16]; // x0 | x23
  char (*v17)[16]; // x1
  unsigned char *v18; // x8
  long *v19; // x11 | x19 | x8
  unsigned long v20; // d0 | stack - 0x78 | x11 | x28 | x9
  unsigned int v21; // w10 | w20 | w8 | w9
  long *v22; // x10 | x11 | x19 | x8
  long v23; // x11 | x12 | x2 | x9
  long v24; // x1 | x12 | x14 | x16
  char (*v25)[16]; // stack - 0x128 | stack - 0x70 | x1 | x19 | x3 | x8
  long v26; // x22 | x8 | x9
  unsigned long *v27; // x12 | x23
  unsigned int v28; // w25
  char v29 [16]; // d0 | q0
  char v30; // h0 | w9
  char v31; // s0
  char v32; // s0
  char v33 [16]; // d1 | q1 | q2 | stack - 0x108 | stack - 0x110
  char v34 [16]; // q0 | q1 | stack - 0xf0
  void *v35; // q0 | stack - 0xd8
  char (**v36)[16]; // d0 | d1 | stack - 0xd0 | x9
  void *v37; // q0 | q1 | stack - 0xc8
  long v38; // d0 | stack - 0x120 | stack - 0xc0
  long v39; // q0 | stack - 0x118 | stack - 0xb8
  long v40; // d0 | d1 | stack - 0x110 | stack - 0xb0
  long v41; // q0 | q1 | stack - 0x108 | stack - 0xa8
  char v42 [16]; // d0 | d2 | q0 | q1 | q2 | stack - 0x100 | stack - 0xa0
  char v43 [16]; // d0 | d3 | q0 | q1 | q3 | stack - 0x90 | stack - 0xf0
  
  (**(void **)*a2)(v10,&a2[3],a2[1],a2[2]);
  *(unsigned __int128 *)v14 = *a1;
  *(unsigned __int128 *)v33 = a1[1];
  v18 = &((unsigned char *)*a1)[8];
  v5 = *v18;
  if (v5 != 2) { // branch-flip
    v21 = ((unsigned int *)*a1)[1] ^ ((unsigned int)(*(int *)*a1 * 0x27220a95) >> 0x1b | *(int *)*a1 * -0x1bbead60);
    v21 = (unsigned int)v5 ^ (v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60);
    v21 = v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60;
    if (v5 & 1) { // branch-flip
      v21 = *(unsigned int *)((long)*a1 + 9) ^ (v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60);
      v26 = 0xd;
      v23 = 9;
      v24 = 5;
    }
    else {
      v21 = (v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60) ^ 0x14;
      v21 = v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60;
      v21 = *(unsigned int *)((long)*a1 + 9) ^ (v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60);
      v21 = *(unsigned int *)((long)*a1 + 0xd) ^ (v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60);
      v26 = 0x11;
      v23 = 0xd;
      v24 = 9;
    }
    v21 = *(unsigned int *)&v18[v24] ^ (v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60);
    v21 = *(unsigned int *)&v18[v23] ^ (v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60);
    v21 = *(unsigned int *)&v18[v26] ^ (v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60);
  }
  else {
    v21 = *(unsigned int *)((long)*a1 + 9) ^ 0xab13c2e7;
    v21 = *(unsigned int *)((long)*a1 + 0xd) ^ (v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60);
    v21 = *(unsigned int *)&a1[1][1] ^ (v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60);
    v21 = *(unsigned int *)&a1[1][5] ^ (v21 * 0x27220a95 >> 0x1b | v21 * -0x1bbead60);
  }
  v21 *= 0x27220a95;
  v15 = (long *)__RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1G_13RegisterEntryNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB1I_(a0 + 8);
  v28 = 0;
  v26 = 0;
  v25 = a1;
  while (!*v15) {
    v7 = 1 << (unsigned long)(v21 >> (unsigned long)(v28 & 0x1f) & 0x1f);
    v4 = *(unsigned int *)&v15[0x22];
    v1 = v4 & v7 - 1;
    v30 = POPCOUNT((char)(v1 >> 8));
    v31 = POPCOUNT((char)(v1 >> 0x10));
    v32 = POPCOUNT((char)(v1 >> 0x18));
    v8 = CONCAT41(CONCAT13(v32,CONCAT12(v31,CONCAT11(v30,POPCOUNT((char)v1)))) >> 8,POPCOUNT((char)v1) + v30 + v31 + v32);
    v20 = v8;
    if (!(v4 & v7)) {
      *(unsigned int *)&v15[0x22] = v4 | v7;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1c0,8);
      if (v16) { // branch-flip
        *(unsigned long *)&v29[8] = 1;
        *(unsigned long *)v29 = 1;
        *v16 = *(unsigned __int128 *)v29;
        *(unsigned long *)v16[1] = 1;
        *(unsigned long *)&v16[0x1b][8] = 0;
        v1 = *(unsigned int *)&v15[1];
        v25 = (char (*)[16])(unsigned long)v1;
        v11 = v20;
        if ((unsigned int)v8 <= v1) {
          if (v1 == 0x20) {
            v13 = v16;
            __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueassertion failed: existing.is_none()worktree merge requires materialized merge inputshistory delta is missing its authored parentwinning worktree reset is missing its parent worktreeplanned cached snapshot is no longer availableplanned delta is missingplanned base snapshot is missingstored history latest state was not migratedtimeline existence was checked abovecandidate versions come from the snapshot cacherecent snapshot versions are initializedmerge preview requires a worktree mergemerge preview base is missing its worktreemerge preview incoming side is missing its worktreemerge preview target was not materializedmerge preview target is missing its worktreemerge preview result is missing its worktreetimeline runtime state was initialized above",0x2b,&v13,0x1099395e8,s_1099399a8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          memmove(&v15[v20 + 3],&v15[v20 + 2],((long)v25 - v20) * 8);
          v15[v20 + 2] = (long)v16;
          *(unsigned int *)&v15[1] = v1 + 1;
          goto label_105d525d8;
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1c0);
      }
      v13 = (char (*)[16])&v11;
      v35 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v36 = v12;
      v37 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v12[0] = v25;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10943603c,&v13,s_10993bc78);
      a1 = v17;
      __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1c_13RegisterEntryNtNtB7_9allocator12ArcAllocatorE15split_leaf_nodeB1e_(v15,a1,v14,v21,v26); // return-dupe
      return;
    }
label_105d525d8:
    v15 = (long *)__RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1G_13RegisterEntryNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutB1I_(&v15[v20 + 2]);
    v26 += 1;
    v28 += 5;
  }
  if (*v15 != 1) {
    v19 = (long *)v15[2];
    v26 = v15[3];
    if (v26) {
      v23 = v26 * 0x68;
      v24 = *(long *)((long)*a1 + 9);
      if (v5 & 1) { // branch-flip
        v22 = v19;
        do {
          v6 = *(unsigned char *)&v22[1];
          if (((v5 == 2) == (v6 == 2)) && (((v6 == 2 || (v6 == (v5 & 1) && *v22 == *(long *)*a1)) && (*(long *)((long)v22 + 0x11) == *(long *)&a1[1][1] && *(long *)((long)v22 + 9) == v24)))) goto label_105d52950;
          v22 = &v22[0xd];
          v23 -= 0x68;
        } while (v23);
      }
      else {
        v22 = (long *)((long)v19 + 9);
        do {
          v6 = ((unsigned char *)v22)[-1];
          if ((v5 == 2) == (v6 == 2)) {
            if (v6 != 2) { // branch-flip
              if ((v6 == (v5 & 1) && *(long *)((long)v22 + -9) == *(long *)*a1) && ((*v22 == *(long *)((long)*a1 + 9) && v22[1] == *(long *)&a1[1][1]) && *(int *)&v22[2] == *(int *)&a1[1][9])) goto label_105d5294c;
            }
            else if (v22[1] == *(long *)&a1[1][1] && *v22 == v24) goto label_105d5294c;
          }
          v22 = &v22[0xd];
          v23 -= 0x68;
        } while (v23);
      }
    }
    v13 = *(char (**)[16])*a1;
    v35 = ((void **)*a1)[1];
    v36 = *(char (***)[16])a1[1];
    v37 = *(void **)&a1[1][8];
    v38 = *(unsigned long *)v14;
    v39 = *(unsigned long *)&v14[8];
    v40 = *(unsigned long *)v33;
    v41 = *(unsigned long *)&v33[8];
    memcpy(&v42,&v10,0x10);
    memcpy(&v43,&v34,0x10);
    if (v26 == v15[1]) {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1S_13RegisterEntryEE8grow_oneB1U_(&v15[1]);
      v19 = (long *)v15[2];
    }
    v19 = &v19[v26 * 0xd];
    v19[4] = v38;
    v19[5] = v39;
    v19[6] = v40;
    v19[7] = v41;
    v19[8] = *(unsigned long *)v42;
    v19[9] = *(unsigned long *)&v42[8];
    v19[10] = *(unsigned long *)v43;
    v19[0xb] = *(unsigned long *)&v43[8];
    *v19 = (long)v13;
    v19[1] = (long)v35;
    v19[2] = (long)v36;
    v19[3] = (long)v37;
    *(unsigned int *)&v19[0xc] = v21;
    v15[3] = v26 + 1;
    return;
  }
  v19 = &v15[1];
  v20 = v15[0x35];
  v22 = v19;
  if (5 <= v20)
    v22 = (long *)*v19;
  v23 = 0x1a8;
  if (5 <= v20)
    v23 = 0x10;
  if (*(long *)((long)v15 + v23)) {
    v23 = *(long *)((long)v15 + v23) * 0x68;
    v24 = *(long *)((long)*a1 + 9);
    if (v5 & 1) { // branch-flip
      do {
        v6 = *(unsigned char *)&v22[1];
        if ((((v5 == 2) == (v6 == 2)) && ((v6 == 2 || (v6 == (v5 & 1) && *v22 == *(long *)*a1)))) && (*(long *)((long)v22 + 0x11) == *(long *)&a1[1][1] && *(long *)((long)v22 + 9) == v24)) goto label_105d52950;
        v22 = &v22[0xd];
        v23 -= 0x68;
      } while (v23);
    }
    else {
      v22 = (long *)((long)v22 + 9);
      do {
        v6 = ((unsigned char *)v22)[-1];
        if ((v5 == 2) == (v6 == 2)) {
          if (v6 != 2) { // branch-flip
            if ((v6 == (v5 & 1) && *(long *)((long)v22 + -9) == *(long *)*a1) && ((*v22 == *(long *)((long)*a1 + 9) && v22[1] == *(long *)&a1[1][1]) && *(int *)&v22[2] == *(int *)&a1[1][9])) goto label_105d5294c;
          }
          else if (v22[1] == *(long *)&a1[1][1] && *v22 == v24) goto label_105d5294c;
        }
        v22 = &v22[0xd];
        v23 -= 0x68;
      } while (v23);
    }
  }
  v27 = (unsigned long *)&v15[2];
  if ((v20 <= 4) || (*v27 <= 0x1f)) {
    v9 = (unsigned long *)&v15[0x35];
    v13 = *(char (**)[16])*a1;
    v35 = ((void **)*a1)[1];
    v36 = *(char (***)[16])a1[1];
    v37 = *(void **)&a1[1][8];
    v38 = *(unsigned long *)v14;
    v39 = *(unsigned long *)&v14[8];
    v40 = *(unsigned long *)v33;
    v41 = *(unsigned long *)&v33[8];
    if (5 <= v20) { // branch-flip
      v2 = v20;
      v9 = v27;
      v20 = *v27;
      v15 = (long *)*v19;
    }
    else {
      v2 = 4;
      v15 = v19;
    }
    memcpy(&v42,&v10,0x10);
    memcpy(&v43,&v34,0x10);
    if (v20 != v2) // branch-flip
      v27 = v9;
    else {
      __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1O_13RegisterEntryEj4_E21reserve_one_uncheckedB1Q_(v19);
      v15 = (long *)*v19;
      v20 = *v27;
    }
    v15 = &v15[v20 * 0xd];
    *v15 = (long)v13;
    v15[1] = (long)v35;
    v15[2] = (long)v36;
    v15[3] = (long)v37;
    v15[8] = *(unsigned long *)v42;
    v15[9] = *(unsigned long *)&v42[8];
    v15[10] = *(unsigned long *)v43;
    v15[0xb] = *(unsigned long *)&v43[8];
    v15[4] = v38;
    v15[5] = v39;
    v15[6] = v40;
    v15[7] = v41;
    *(unsigned int *)&v15[0xc] = v21;
    *v27 = *v27 + 1;
    return;
  }
  __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1c_13RegisterEntryNtNtB7_9allocator12ArcAllocatorE15split_leaf_nodeB1e_(v15,a1,v14,v21,v26);
  return;
label_105d5294c:
  v22 = (long *)((long)v22 + -9);
label_105d52950:
  v30 = *(char *)&v22[5];
  v26 = v22[8];
  v24 = v22[9];
  v23 = v22[10];
  v3 = v22[0xb];
  *(char (*)[16])&v22[4] = *(unsigned __int128 *)v14;
  *(char (*)[16])&v22[6] = *(unsigned __int128 *)v33;
  *(char (*)[16])&v22[8] = *(unsigned __int128 *)v10;
  *(char (*)[16])&v22[10] = *(unsigned __int128 *)v34;
  if (v30 == '\xff')
    return;
  (**(void **)(v26 + 0x20))(v3,v24,v23);
  return;
}
