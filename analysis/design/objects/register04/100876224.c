// Generated c pseudocode; not original source.
// Address: 0x100876224; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_5EntryNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB17_13RegisterEntryNtNtB8_9allocator12ArcAllocatorE14or_insert_withNCNvMs11_B17_INtB17_15HistorySnapshotB2a_NtB17_12WorktreeFileE18apply_register_set0ECs8hsSsqM5tuH_9delta_app(long *a0) // return-dupe x3
{
  unsigned int v1; // s0 | w10 | w20
  unsigned long v2; // x10
  long v3; // x0
  unsigned int v4; // w9
  unsigned char v5; // w0 | w15
  unsigned int v6; // w8
  undefined5 v7; // tmp
  char v8 [16]; // d0 | q3 | stack - 0x117 | stack - 0x118 | stack - 0x120
  char v9 [16]; // d1 | q1 | q2 | stack - 0x108 | stack - 0x110
  char v10 [16]; // q1 | stack - 0x100 | stack - 0xf8
  char v11 [16]; // d1 | q0 | q1 | stack - 0x88 | stack - 0x90 | stack - 0xe8 | stack - 0xf0
  char v12 [16]; // q0
  char v13 [16]; // d0 | q0 | stack - 0x120 | stack - 0xb8 | stack - 0xc0
  char v14 [16]; // d1 | q1 | stack - 0x108 | stack - 0x110 | stack - 0xa8 | stack - 0xb0
  int v15; // w8
  int v16; // stack - 0x150 | w11
  unsigned long v17; // d0 | stack - 0x78 | x19
  long *v18 [2]; // stack - 0x70 | x20
  char (*v19)[16]; // d0 | stack - 0xe0 | x0 | x24 | x9
  long v20; // d0 | stack - 0x120
  unsigned long v21; // d1 | stack - 0x130 | stack - 0x140 | stack - 0x158 | x0 | x19
  long *v22; // x0 | x20 | x22
  char (*v23)[16]; // stack - 0x160 | x0 | x1 | x11 | x24
  unsigned int v24; // w8
  int v25; // w8
  unsigned long *v26; // x8
  unsigned int v27; // w10 | w11 | w21 | w9
  long *v28; // x12 | x20 | x8 | x9
  long *v29; // x12 | x20 | x8 | x9
  unsigned long v30; // d0 | stack - 0x78 | x10 | x12 | x19 | x9
  long v31; // x1 | x13
  long v32; // x12 | x13 | x2 | x9
  long *v33; // stack - 0x70 | x20
  long v34; // q1 | stack - 0x138 | x0 | x10 | x23 | x8
  char (*v35)[16]; // x0 | x11 | x24
  unsigned int v36; // w25
  unsigned int v37; // w26
  char v38 [16]; // d0 | q0 | stack - 0x150
  char v39; // h0 | w9
  char v40; // s0
  char v41; // s0
  char (*v42)[16]; // stack - 0x160 | x1 | x10 | x13
  unsigned int v43; // stack - 0x14c | w10
  unsigned char v44; // stack - 0x148 | w25
  unsigned int v45; // stack - 0x147 | w11 | w9
  unsigned int v46; // stack - 0x143 | w10 | w11
  unsigned int v47; // stack - 0x13f | w10
  unsigned int v48; // stack - 0x13b | w10
  int v49; // stack - 0x137 | w2 | w5
  undefined3 v50; // stack - 0x133
  long v51; // stack - 0x130 | x0
  char v52; // stack - 0x118
  undefined7 v53; // stack - 0x117
  long v54; // d1 | stack - 0x110
  long v55; // q1 | stack - 0x108
  unsigned long v56; // stack - 0x100
  unsigned long v57; // stack - 0xf8
  unsigned long v58; // d1 | stack - 0x90 | stack - 0xf0
  unsigned long v59; // q1 | stack - 0x88 | stack - 0xe8
  void *v60; // q0 | stack - 0xd8
  long **v61; // d1 | stack - 0xd0 | x9
  void *v62; // q1 | stack - 0xc8
  long v63; // d0 | stack - 0x120 | stack - 0xc0
  long v64; // q0 | stack - 0xb8
  long v65; // d0 | d1 | stack - 0x110 | stack - 0xb0
  long v66; // q0 | q1 | stack - 0x108 | stack - 0xa8
  char v67 [16]; // d0 | q0 | q2 | stack - 0x100 | stack - 0xa0 | stack - 0xf8
  char v68 [16]; // d0 | d1 | q0 | q1 | q3 | stack - 0x88 | stack - 0x90 | stack - 0xe8 | stack - 0xf0
  
  v23 = (char (*)[16])&a0[1];
  if (*a0 != 1) { // branch-flip
    v21 = a0[5];
    if (__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1d_13RegisterEntryNtNtB8_9allocator12ArcAllocatorE7get_mutB1b_ECs8hsSsqM5tuH_9delta_app(v21,v23))
      return;
    v21 = __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953ad68);
    v15 = v25;
label_1008762e8:
    v24 = v15;
    v30 = (unsigned long)&v16 | 8;
    v27 = (v43 ^ ((unsigned int)(v16 * v24) >> 0x1b | v16 * v24 * 0x20)) * v24;
    v27 = (v36 ^ (v27 >> 0x1b | v27 * 0x20)) * v24;
    v27 = (v27 >> 0x1b | v27 * 0x20) * v24;
    if (v36 & 1) { // branch-flip
      v27 = v45 ^ (v27 >> 0x1b | v27 * 0x20);
      v34 = 0xd;
      v32 = 9;
      v31 = 5;
    }
    else {
      v27 = ((v27 >> 0x1b | v27 * 0x20) ^ 0x14) * v24;
      v27 = (v27 >> 0x1b | v27 * 0x20) * v24;
      v27 = (v45 ^ (v27 >> 0x1b | v27 * 0x20)) * v24;
      v27 = v46 ^ (v27 >> 0x1b | v27 * 0x20);
      v34 = 0x11;
      v32 = 0xd;
      v31 = 9;
    }
    v27 = (*(unsigned int *)(v30 + v31) ^ (v27 * v24 >> 0x1b | v27 * v24 * 0x20)) * v24;
    v27 = (*(unsigned int *)(v30 + v32) ^ (v27 >> 0x1b | v27 * 0x20)) * v24;
    v27 = *(unsigned int *)(v30 + v34) ^ (v27 >> 0x1b | v27 * 0x20);
  }
  else {
    v24 = 0x27220a95;
    *(unsigned __int128 *)v38 = *v23;
    v21 = a0[3];
    v34 = a0[4];
    v46._0_3_ = SUB163(*(unsigned __int128 *)v38,0xd);
    v45 = SUB164(*(unsigned __int128 *)v38,9);
    v44 = SUB161(*(unsigned __int128 *)v38,8);
    v43 = SUB164(*(unsigned __int128 *)v38,4);
    v16 = SUB164(*(unsigned __int128 *)v38,0);
    v48._0_3_ = (undefined3)(v21 >> 0x28);
    v47 = v21 >> 8;
    ((char *)&v46)[3] = (char)v21;
    v50 = (undefined3)((unsigned long)v34 >> 0x28);
    v49 = (unsigned long)v34 >> 8;
    ((char *)&v48)[3] = (char)v34;
    v21 = a0[5];
    v56 = 0x109538818;
    v57 = 1;
    v58 = 0;
    v59 = 0;
    v52 = 2;
    v36 = v44;
    v42 = v23;
    v51 = v21;
    v15 = 0x27220a95;
    if (v44 != 2) goto label_1008762e8;
    v27 = v46 ^ ((v45 ^ 0xab13c2e7) * 0x27220a95 >> 0x1b | (v45 ^ 0xab13c2e7) * -0x1bbead60);
    v27 = v47 ^ (v27 * 0x27220a95 >> 0x1b | v27 * -0x1bbead60);
    v27 = v48 ^ (v27 * 0x27220a95 >> 0x1b | v27 * -0x1bbead60);
    v36 = 2;
  }
  v27 *= v24;
  v22 = (long *)__RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1G_13RegisterEntryNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(v21);
  v37 = 0;
  v34 = 0;
  while (!*v22) {
    v6 = 1 << (unsigned long)(v27 >> (unsigned long)(v37 & 0x1f) & 0x1f);
    v4 = *(unsigned int *)&v22[0x22];
    v1 = v4 & v6 - 1;
    v39 = POPCOUNT((char)(v1 >> 8));
    v40 = POPCOUNT((char)(v1 >> 0x10));
    v41 = POPCOUNT((char)(v1 >> 0x18));
    v7 = CONCAT41(CONCAT13(v41,CONCAT12(v40,CONCAT11(v39,POPCOUNT((char)v1)))) >> 8,POPCOUNT((char)v1) + v39 + v40 + v41);
    v30 = v7;
    v23 = v35;
    if (!(v4 & v6)) {
      *(unsigned int *)&v22[0x22] = v4 | v6;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v23 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1c0,8);
      if (v23) { // branch-flip
        *(unsigned long *)&v38[8] = 1;
        *(unsigned long *)v38 = 1;
        *v23 = *(unsigned __int128 *)v38;
        *(long *)v23[1] = 1;
        ((long *)v23[0x1b])[1] = 0;
        v1 = *(unsigned int *)&v22[1];
        v33 = (long *)(unsigned long)v1;
        v35 = v23;
        v17 = v30;
        if ((unsigned int)v7 <= v1) {
          if (v1 == 0x20) {
            v19 = v23;
            __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuetitlebar-statustitlebar-status-spinnertitlebar-status-cancel",0x2b,&v19,0x109539528,0x10953a168); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          memmove(&v22[v30 + 3],&v22[v30 + 2],((long)v33 - v30) * 8);
          v22[v30 + 2] = (long)v23;
          *(unsigned int *)&v22[1] = v1 + 1;
          goto label_1008763a4;
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1c0);
      }
      v19 = (char (*)[16])&v17;
      v60 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v61 = v18;
      v62 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v18[0] = v33;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109360ba8,&v19,0x10953d3c0);
      goto label_100876860;
    }
label_1008763a4:
    v22 = (long *)__RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1G_13RegisterEntryNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(&v22[v30 + 2]);
    v34 += 1;
    v37 += 5;
    v35 = v23;
  }
  if (*v22 != 1) {
    v28 = (long *)v22[2];
    v34 = v22[3];
    if (v34) {
      v32 = v34 * 0x68;
      if (v36 & 1) { // branch-flip
        v29 = v28;
        do {
          v5 = *(unsigned char *)&v29[1];
          if (((v36 == 2) == (v5 == 2)) && (((v5 == 2 || ((unsigned int)v5 == (v36 & 1) && *v29 == CONCAT44(v43,v16))) && (*(long *)((long)v29 + 0x11) == CONCAT44(v48,v47) && *(long *)((long)v29 + 9) == CONCAT44(v46,v45))))) goto label_100876730;
          v29 = &v29[0xd];
          v32 -= 0x68;
        } while (v32);
      }
      else {
        v29 = (long *)((long)v28 + 9);
        do {
          v5 = ((unsigned char *)v29)[-1];
          if ((v36 == 2) == (v5 == 2)) {
            if (v5 != 2) { // branch-flip
              if (((unsigned int)v5 == (v36 & 1) && *(long *)((long)v29 + -9) == CONCAT44(v43,v16)) && ((*v29 == CONCAT44(v46,v45) && v29[1] == CONCAT44(v48,v47)) && *(int *)&v29[2] == v49)) goto label_10087672c;
            }
            else if (v29[1] == CONCAT44(v48,v47) && *v29 == CONCAT44(v46,v45)) goto label_10087672c;
          }
          v29 = &v29[0xd];
          v32 -= 0x68;
        } while (v32);
      }
    }
    v19 = *(char (**)[16])*v42;
    v60 = ((void **)*v42)[1];
    v61 = *(long ***)v42[1];
    v62 = ((void **)v42[1])[1];
    v64 = CONCAT71(v53,v52);
    v63 = v20;
    v65 = v54;
    v66 = v55;
    *(unsigned long *)&v67[8] = v57;
    *(unsigned long *)v67 = v56;
    *(unsigned long *)&v68[8] = v59;
    *(unsigned long *)v68 = v58;
    if (v34 == v22[1]) {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1S_13RegisterEntryEE8grow_oneB1U_(&v22[1]);
      v28 = (long *)v22[2];
    }
    v28 = &v28[v34 * 0xd];
    v28[4] = v63;
    v28[5] = v64;
    v28[6] = v65;
    v28[7] = v66;
    v28[8] = *(unsigned long *)v67;
    v28[9] = *(unsigned long *)&v67[8];
    v28[10] = *(unsigned long *)v68;
    v28[0xb] = *(unsigned long *)&v68[8];
    *v28 = (long)v19;
    v28[1] = (long)v60;
    *(unsigned long *)&v12[8] = (unsigned long)v62;
    *(unsigned long *)v12 = (unsigned long)v61;
    *(char (*)[16])&v28[2] = *(unsigned __int128 *)v12;
    *(unsigned int *)&v28[0xc] = v27;
    v22[3] = v34 + 1;
    goto label_1008767f0;
  }
  v33 = &v22[1];
  v30 = v22[0x35];
  v35 = (char (*)[16])&v22[2];
  v28 = v33;
  if (5 <= v30)
    v28 = (long *)*v33;
  v32 = 0x1a8;
  v23 = (char (*)[16])&v22[0x35];
  if (5 <= v30) {
    v32 = 0x10;
    v23 = v35;
  }
  if (*(long *)((long)v22 + v32)) {
    v32 = *(long *)((long)v22 + v32) * 0x68;
    if (v36 & 1) { // branch-flip
      v29 = v28;
      do {
        v5 = *(unsigned char *)&v29[1];
        if ((((v36 == 2) == (v5 == 2)) && ((v5 == 2 || ((unsigned int)v5 == (v36 & 1) && *v29 == CONCAT44(v43,v16))))) && (*(long *)((long)v29 + 0x11) == CONCAT44(v48,v47) && *(long *)((long)v29 + 9) == CONCAT44(v46,v45))) goto label_100876730;
        v29 = &v29[0xd];
        v32 -= 0x68;
      } while (v32);
    }
    else {
      v29 = (long *)((long)v28 + 9);
      do {
        v5 = ((unsigned char *)v29)[-1];
        if ((v36 == 2) == (v5 == 2)) {
          if (v5 != 2) { // branch-flip
            if (((unsigned int)v5 == (v36 & 1) && *(long *)((long)v29 + -9) == CONCAT44(v43,v16)) && ((*v29 == CONCAT44(v46,v45) && v29[1] == CONCAT44(v48,v47)) && *(int *)&v29[2] == v49)) goto label_10087672c;
          }
          else if (v29[1] == CONCAT44(v48,v47) && *v29 == CONCAT44(v46,v45)) goto label_10087672c;
        }
        v29 = &v29[0xd];
        v32 -= 0x68;
      } while (v32);
    }
  }
  if ((v30 <= 4) || (*(unsigned long *)*v35 <= 0x1f)) {
    v19 = *(char (**)[16])*v42;
    v60 = ((void **)*v42)[1];
    v61 = *(long ***)v42[1];
    v62 = ((void **)v42[1])[1];
    v64 = CONCAT71(v53,v52);
    v63 = v20;
    v65 = v54;
    v66 = v55;
    *(unsigned long *)&v67[8] = v57;
    *(unsigned long *)v67 = v56;
    if (5 <= v30) { // branch-flip
      v2 = v30;
      v30 = *(unsigned long *)*v35;
    }
    else {
      v2 = 4;
    }
    *(unsigned long *)&v68[8] = v59;
    *(unsigned long *)v68 = v58;
    if (v30 == v2) goto label_100876898;
    goto label_100876668;
  }
label_100876860:
  __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1c_13RegisterEntryNtNtB7_9allocator12ArcAllocatorE15split_leaf_nodeB1e_(v22,v42,&v20,v27,v34);
  v34 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1d_13RegisterEntryNtNtB8_9allocator12ArcAllocatorE7get_mutB1b_ECs8hsSsqM5tuH_9delta_app(v21,&v16);
  goto label_1008767fc;
label_10087672c:
  v29 = (long *)((long)v29 + -9);
label_100876730:
  v39 = *(char *)&v29[5];
  v34 = v29[8];
  v31 = v29[9];
  v32 = v29[10];
  v3 = v29[0xb];
  *(unsigned long *)&v10[8] = v57;
  *(unsigned long *)v10 = v56;
  *(unsigned long *)&v11[8] = v59;
  *(unsigned long *)v11 = v58;
  v8[8] = v52;
  *(unsigned long *)v8 = v20;
  memcpy(&v8[9],&v53,7);
  *(unsigned long *)&v9[8] = v55;
  *(unsigned long *)v9 = v54;
  *(char (*)[16])&v29[4] = *(unsigned __int128 *)v8;
  *(char (*)[16])&v29[6] = *(unsigned __int128 *)v9;
  *(char (*)[16])&v29[8] = *(unsigned __int128 *)v10;
  *(char (*)[16])&v29[10] = *(unsigned __int128 *)v11;
  if (v39 != '\xff') {
    (**(void **)(v34 + 0x20))(v3,v31,v32);
    v23 = v35;
    if (__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1d_13RegisterEntryNtNtB8_9allocator12ArcAllocatorE7get_mutB1b_ECs8hsSsqM5tuH_9delta_app(v21,&v16))
      return;
    goto label_10087688c;
  }
label_1008767f0:
  v34 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1d_13RegisterEntryNtNtB8_9allocator12ArcAllocatorE7get_mutB1b_ECs8hsSsqM5tuH_9delta_app(v21,&v16);
label_1008767fc:
  v23 = v35;
  if (v34)
    return;
label_10087688c:
  do {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953b1d0);
    v35 = v23;
label_100876898:
    v23 = v35;
    __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1O_13RegisterEntryEj4_E21reserve_one_uncheckedCs8hsSsqM5tuH_9delta_app(v33);
    v28 = *v33;
    v30 = *(unsigned long *)*v23;
label_100876668:
    v26 = (unsigned long *)((long)v28 + v30 * 0x68);
    *v26 = (unsigned long)v19;
    v26[1] = (unsigned long)v60;
    v26[2] = (unsigned long)v61;
    v26[3] = (unsigned long)v62;
    *(unsigned long *)&v13[8] = v64;
    *(unsigned long *)v13 = v63;
    *(unsigned long *)&v14[8] = v66;
    *(unsigned long *)v14 = v65;
    *(char (*)[16])&v26[8] = *(unsigned __int128 *)v67;
    *(char (*)[16])&v26[10] = *(unsigned __int128 *)v68;
    *(char (*)[16])&v26[4] = *(unsigned __int128 *)v13;
    *(char (*)[16])&v26[6] = *(unsigned __int128 *)v14;
    *(unsigned int *)&v26[0xc] = v27;
    *(long *)*v23 = *(long *)*v23 + 1;
  } while (!__RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1d_13RegisterEntryNtNtB8_9allocator12ArcAllocatorE7get_mutB1b_ECs8hsSsqM5tuH_9delta_app(v21,&v16));
  return;
}
