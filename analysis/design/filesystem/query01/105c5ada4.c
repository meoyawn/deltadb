// Generated c pseudocode; not original source.
// Address: 0x105c5ada4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE13cycle_membersB7_(unsigned long *a0,void *a1,unsigned long *a2) // return-dupe
{
  char v1; // w12
  long v2; // stack - 0x147 | stack - 0x180 | stack - 0x1b8 | x1 | x20 | x8 | x9
  long v3; // x26 | x8
  unsigned char v4; // stack - 0x1c4 | w19 | w24 | w28 | w9
  char v5; // w9
  char v6; // w10
  unsigned long *v7; // x0 | x21 | x27 | x9
  char v8 [16]; // q0 | stack - 0x100 | stack - 0x11f | stack - 0x120 | stack - 0x1c4 | stack - 0xa7 | stack - 0xa8 | w19 | w24 | w28 | w9
  char v9 [16]; // q0 | stack - 0x11f | stack - 0x120 | stack - 0xc1
  char v10 [16]; // q1 | stack - 0x10f | stack - 0x110 | stack - 0x117 | stack - 0x118 | stack - 0x98 | stack - 0x9f | stack - 0xa0 | stack - 0xc0 | stack - 0xc1 | stack - 0xc8 | stack - 0xf0
  unsigned long v11; // x19 | x25
  long v12; // stack - 0x13f | stack - 0x1b0 | x10
  unsigned long *v13; // stack - 0x150 | stack - 0x1a0 | x8 | x9
  unsigned long *v14; // d0 | stack - 0x128 | stack - 0x1c0 | stack - 0xb0 | x22 | x27 | x8
  long v15; // d0 | ram 0x1099311b0 | stack - 0x170 | x9
  unsigned long *v16; // d0 | stack - 0x128 | stack - 0x1c0 | stack - 0xb0 | x22 | x27 | x8
  unsigned long v17; // stack - 0x188 | x8
  bool v18; // tmpzr | zr
  int v19; // w0 | w8
  unsigned long *v20; // x0 | x10 | x21 | x24 | x8
  unsigned long *v21; // x0 | x10 | x21 | x8
  unsigned long *v22; // x0 | x11 | x22 | x9
  char v23; // w12 | w8 | w9
  long v24; // x8
  char (*v25)[16]; // x8
  unsigned long v26; // stack - 0x178 | x11 | x19 | x2 | x25 | x8 | x9
  unsigned long v27; // stack - 0x178 | x11 | x24 | x9
  unsigned long *v28; // x0 | x11 | x22 | x9
  unsigned long *v29; // x0 | x10 | x21 | x9
  unsigned long *v30; // x0 | x19 | x21 | x27 | x9
  unsigned long v31; // x21
  unsigned long *v32; // stack - 0x1c0 | x22 | x27 | x8
  unsigned long *v33; // stack - 0x1c0 | x22 | x24 | x27 | x8
  unsigned long v34; // x11 | x23
  unsigned long v35; // x25
  unsigned long *v36; // x27
  long v37; // stack - 0x180 | x20 | x8
  unsigned long v38; // stack - 0x178 | x19 | x24 | x8
  long v39; // q0 | ram 0x1099311b8 | stack - 0x168 | x9
  char v40 [16]; // q1 | ram 0x1099311c0 | stack - 0x160
  unsigned char v41; // stack - 0x148 | w28
  long v42; // stack - 0x147 | stack - 0x1b8 | x8 | x9
  long v43; // stack - 0x13f | stack - 0x1b0 | x10 | x11
  int v44; // stack - 0x137 | w13
  int v45; // stack - 0x130 | stack - 0x194 | w10 | w8
  unsigned char v46; // stack - 0x120 | stack - 0x1c4 | stack - 0xa8 | w19 | w24 | w28 | w9
  undefined7 v47; // stack - 0x11f | stack - 0xa7
  char v48; // stack - 0x118 | stack - 0xa0
  undefined7 v49; // stack - 0x117 | stack - 0x9f | stack - 0xc8
  char v50; // stack - 0x110 | stack - 0x98 | stack - 0xc1
  undefined7 v51; // stack - 0x10f | stack - 0xc0
  unsigned long v52; // q0 | stack - 0x108 | stack - 0xb9 | w9 | x10 | x8 | x9
  unsigned long v53; // q0 | stack - 0x108 | stack - 0xb9 | stack - 0xe0 | x10 | x8
  long v54; // d0 | stack - 0x11f | stack - 0xd0 | x8
  undefined7 v55; // stack - 0x117 | stack - 0x9f | stack - 0xc8
  char v56; // stack - 0x110 | stack - 0x98 | stack - 0xc1
  undefined7 v57; // stack - 0x10f | stack - 0xc0
  unsigned long v58; // q0 | stack - 0x108 | stack - 0xb9 | x10 | x8
  unsigned char v59; // stack - 0x120 | stack - 0x1c4 | stack - 0xa8 | w19 | w24 | w28 | w9
  undefined7 v60; // stack - 0x11f | stack - 0xa7
  char v61; // stack - 0x118 | stack - 0xa0
  undefined7 v62; // stack - 0x117 | stack - 0x9f | stack - 0xc8
  char v63; // stack - 0x110 | stack - 0x98 | stack - 0xc1
  int v64; // stack - 0x97 | w12
  undefined3 v65; // stack - 0x93
  unsigned long v66; // q0 | stack - 0x108 | stack - 0x90 | stack - 0xb9 | x10 | x8
  long v67; // stack - 0x190 | stack - 0x88 | x8
  unsigned long v68; // stack - 0x80
  
  v17 = 0;
  v37 = 8;
  v38 = 0;
  v15 = dat_1099311b0;
  v39 = dat_1099311b8;
  memcpy(&v40,&dat_1099311c0,0x10);
  v32 = (unsigned long *)*a2;
  v4 = *(unsigned char *)&a2[1];
  v54 = *(long *)((long)a2 + 9);
  v55 = (undefined7)*(unsigned long *)((long)a2 + 0x11);
  *(unsigned __int128 *)v9 = *(char (*)[16])&a2[3];
  v58 = SUB168(*(unsigned __int128 *)v9,8);
  v57 = SUB167(*(unsigned __int128 *)v9,1);
  v56 = SUB161(*(unsigned __int128 *)v9,0);
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE24root_inode_id_if_visibleB7_(&v13);
  if (v4 != 2) {
    v12 = v43;
    v2 = v42;
    v24 = ((long *)a1)[5];
    v16 = v32;
    v33 = v32;
    v46 = v4;
    while( true ) {
      v48 = (char)((unsigned long)v54 >> 0x38);
      v47 = (undefined7)v54;
      v49 = v55;
      v51 = v57;
      v50 = v56;
      v52 = v58;
      v60 = v47;
      v62 = v55;
      v61 = v48;
      v65 = (undefined3)((undefined7)v57 >> 0x20);
      v64 = (int)v57;
      v63 = v56;
      v66 = v58;
      v14 = v16;
      if ((((v41 != 2) && (v41 == v46)) && (*(int *)&v52 = (int)v58, v18 = (int)v52 == v45, v18)) && (v16 == v13)) {
        v59 = v46; // branch-flip
        if (v41 & 1) {
          if (CONCAT17(v56,v55) != v12 || v54 != v2) goto label_105c5aea4;
        }
        else if ((v54 != v42 || CONCAT17(v56,v55) != v43) || v64 != v44) goto label_105c5aea4;
label_105c5b188:
        *a0 = 0;
        a0[1] = 8;
        a0[2] = 0;
        goto label_105c5b198;
      }
label_105c5aea4:
      v8[8] = v46;
      *(unsigned long *)v8 = (unsigned long)v16;
      memcpy(&v8[9],&v47,7);
      memcpy(&v10[1],&v55,7);
      v10[0] = v48;
      v10[8] = v56;
      memcpy(&v10[9],&v57,7);
      v53 = v58;
      v68 = 0;
      v59 = 2;
      v67 = v24 + 0x10;
      v20 = (unsigned long *)__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&v14,v8);
      if ((!v20) || (*(unsigned char *)&v20[0x88] & 1)) goto label_105c5b188;
      v26 = v20[1];
      if (v20[0xc] <= 1)
        v26 = v20[0xc];
      if (!v26) goto label_105c5b188;
      v21 = (unsigned long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdjINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(&v15,&v16);
      if (v21) {
        v27 = v38;
        v2 = v37;
        v34 = *v21;
        v26 = v38 - v34;
        if (v38 < v34) {
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v34,v38,v38,0x1099314c8);
label_105c5b3c4:
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v33,v20,0x109931318);
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("locations must be non-emptyseal must contain at least one rangeseal ranges must be sorted and non-overlappingseal range could not be resolvedseal ranges must be non-empty and resolvablefragment indexes require parent tracking",0x1b,0x109931330); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v31 = v26 * 0x28;
        if (v26 <= 0x333333333333333) {
          if (v31) { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v35 = 8;
            v22 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,8);
            v11 = v26;
            if (!v22) goto label_105c5b244;
          }
          else {
            v22 = (unsigned long *)0x8;
            v11 = 0;
          }
          if (v27 == v34) goto label_105c5b29c;
          memcpy(v22,(void *)(v2 + v34 * 0x28),v31);
          if (!(v4 & 1)) {
            v28 = v22;
            goto label_105c5b350;
          }
          v28 = v22;
          goto label_105c5b300;
        }
        v35 = 0;
label_105c5b244:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v35,v31);
        break;
      }
      v60 = v47;
      v59 = v46;
      v14 = v16;
      v65 = (undefined3)((undefined7)v51 >> 0x20);
      v64 = (int)v51;
      v63 = v50;
      v62 = v49;
      v61 = v48;
      v66 = v52;
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdjINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v15,&v14,v38);
      v26 = v38;
      if (v38 == v17)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduEE8grow_oneB1U_(&v17);
      v25 = (char (*)[16])(v37 + v26 * 0x28);
      *(unsigned long *)v25[2] = v52;
      v9[8] = v46;
      *(unsigned long *)v9 = (unsigned long)v16;
      memcpy(&v9[9],&v47,7);
      *v25 = *(unsigned __int128 *)v9;
      *(unsigned long *)v25[1] = CONCAT71(v49,v48);
      *(unsigned long *)&v25[1][8] = CONCAT71(v51,v50);
      v38 = v26 + 1;
      v21 = (unsigned long *)v20[1];
      v29 = (unsigned long *)*v20;
      if ((unsigned long *)v20[0xc] <= (unsigned long *)0x1) {
        v21 = (unsigned long *)v20[0xc];
        v29 = v20;
      }
      if (!v21) {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("locations must be non-emptyseal must contain at least one rangeseal ranges must be sorted and non-overlappingseal range could not be resolvedseal ranges must be non-empty and resolvablefragment indexes require parent tracking",0x1b,0x109931330);
      }
      if (v21 != (unsigned long *)0x1) { // branch-flip
        v33 = NULL;
        v20 = (unsigned long *)0x1;
        v30 = v29;
        v7 = v29;
        do {
          v36 = &v7[0xc];
          v5 = *(char *)&v30[1];
          v26 = 0;
          if (v5 != '\x02')
            v26 = v30[0xb];
          v6 = *(char *)&v7[0xd];
          v27 = 0;
          if (v6 != '\x02')
            v27 = v7[0x17];
          v1 = (v6 != '\x02') < (v5 != '\x02');
          if ((v5 != '\x02') < (v6 != '\x02'))
            v1 = '\xff';
          v23 = v27 < v26;
          if (v26 < v27)
            v23 = '\xff';
          if (v26 == v27)
            v23 = v1;
          if ((v6 != '\x02' && v5 != '\x02') && !v23) {
            v26 = v30[5];
            v27 = v7[0x11];
            v23 = v27 < v26;
            if (v26 < v27)
              v23 = '\xff';
            if (v26 == v27) {
              v23 = *(char *)&v30[6] - *(char *)&v7[0x12];
              if (!v23) {
                v26 = 0x10;
                if (!*(char *)&v30[6])
                  v26 = 0x14;
                v19 = memcmp((void *)((long)v30 + 0x31),(void *)((long)v7 + 0x91),v26);
                v23 = 0 < v19;
                if (v19 <= -1)
                  v23 = '\xff';
              }
            }
            if (!v23) {
              v27 = v30[10];
              v34 = v7[0x16];
              v26 = v27;
              if (v34 <= v27)
                v26 = v34;
              v19 = memcmp((void *)(v30[9] + 0x10),(void *)(v7[0x15] + 0x10),v26);
              v3 = v27 - v34;
              if (v19)
                v3 = v19;
              v23 = 0 < v3;
              if (v3 <= -1)
                v23 = '\xff';
            }
          }
          if (v23 <= '\0') {
            v33 = v20;
            v30 = v36;
          }
          v20 = (unsigned long *)((long)v20 + 1);
          v7 = v36;
        } while ((long)v20 - (unsigned long)((long)v21 * 0x60 - 0x60U) / 0x60 != 1);
      }
      else {
        v33 = NULL;
      }
      v20 = v21;
      if (v21 <= v33) goto label_105c5b3c4;
      v29 = &v29[(long)v33 * 0xc];
      if (*(unsigned char *)&v29[1] == 2) break;
      v16 = (unsigned long *)*v29;
      v54 = *(long *)((long)v29 + 9);
      v55 = (undefined7)*(unsigned long *)((long)v29 + 0x11);
      v58 = v29[4];
      v57 = (undefined7)(v29[3] >> 8);
      v56 = (char)v29[3];
      v46 = *(unsigned char *)&v29[1];
    }
  }
  *a0 = 0;
  a0[1] = 8;
  a0[2] = 0;
  goto label_105c5b198;
  while( true ) {
    v28 = &v28[5];
    v31 -= 0x28;
    if (!v31) break;
label_105c5b300:
    if (((*(int *)&v28[4] == *(int *)&a2[4]) && ((unsigned long *)*v28 == v32)) && ((*(unsigned char *)&v28[1] == v4 && (*(long *)((long)v28 + 0x11) == *(long *)((long)a2 + 0x11) && *(long *)((long)v28 + 9) == *(long *)((long)a2 + 9))))) goto label_105c5b3a0;
  }
  goto label_105c5b29c;
label_105c5b3a0:
  *a0 = v11;
  a0[1] = (unsigned long)v22;
  a0[2] = v26;
  goto label_105c5b198;
  while( true ) {
    v28 = &v28[5];
    v31 -= 0x28;
    if (!v31) break;
label_105c5b350:
    if ((((*(int *)&v28[4] == *(int *)&a2[4]) && ((unsigned long *)*v28 == v32)) && (*(unsigned char *)&v28[1] == v4)) && ((*(long *)((long)v28 + 9) == *(long *)((long)a2 + 9) && *(long *)((long)v28 + 0x11) == *(long *)((long)a2 + 0x11)) && *(int *)((long)v28 + 0x19) == *(int *)((long)a2 + 0x19))) goto label_105c5b3a0;
  }
label_105c5b29c:
  *a0 = 0;
  a0[1] = 8;
  a0[2] = 0;
  if (v11)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v11 * 0x28,8);
label_105c5b198:
  if ((v39) && (v2 = v39 * 0x31 + 0x39, v2))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15 + v39 * -0x30 + -0x30,v2,8);
  if (v17) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v17 * 0x28,8);
    return;
  }
  return;
}
