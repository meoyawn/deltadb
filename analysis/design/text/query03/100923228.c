// Generated c pseudocode; not original source.
// Address: 0x100923228; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE10apply_editB1q_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterTINtNtNtB2P_3ops5range5RangejEB4j_EENCINvMsf_NtB8_13worktree_textINtB51_16WorktreeTextFileB1q_E17apply_merge_innerB1q_B1q_B1q_Es0_0EECs8hsSsqM5tuH_9delta_app(unsigned long *a0,unsigned long a1,unsigned long a2,char (*a3)[16],long *a4) // return-dupe x3
{
  unsigned long *v1; // x10
  long v2; // tmp
  unsigned long ***v3; // stack - 0xd8 | x10 | x12 | x19
  unsigned long ***v4; // x21 | x26
  unsigned int v5; // w11
  unsigned long ****v6; // d0 | stack - 0x158 | stack - 0x1c0 | stack - 0x1d8 | stack - 0xc8 | x0 | x15 | x19 | x23 | x8 | x9
  char v7 [16]; // q0 | stack - 0x91 | stack - 0x97 | stack - 0x98 | stack - 0xa0
  char v8 [16]; // q0 | q1 | stack - 0x78 | stack - 0x80 | stack - 0x87 | stack - 0x90
  char v9; // stack - 0x150 | w20
  unsigned long ****v10; // d0 | stack - 0x158 | stack - 0x1c0 | stack - 0x1e0 | x23 | x8 | x9
  unsigned long v11; // stack - 0xa0 | x8
  unsigned long ****v12 [2]; // d0 | stack - 0x158 | stack - 0x1c0 | x8
  unsigned long ***v13; // stack - 0xd8 | x10 | x19 | x8
  char v14; // stack - 0x150 | w20
  long v15; // stack - 0xd0 | x20
  unsigned long ****v16; // d0 | stack - 0x158 | stack - 0x1c0 | stack - 0x1d8 | stack - 0xc8 | x15 | x19 | x8
  bool v17; // cy | tmpcy
  unsigned long ***v18; // stack - 0xd8 | x10 | x19 | x23 | x27 | x5 | x8
  unsigned long ***v19; // x8
  unsigned long ***v20; // x10 | x20 | x8
  unsigned int v21; // w9
  unsigned long ****v22; // d0 | stack - 0x158 | stack - 0x1c0 | x12 | x23 | x8 | x9
  unsigned long *v23; // x10
  unsigned long *v24; // x10
  unsigned long ***v25; // x10 | x20 | x21
  unsigned long ***v26; // x10
  long v27; // x11 | x19 | x20 | x22
  unsigned long ****v28; // d0 | stack - 0x158 | stack - 0x1c0 | stack - 0x1d8 | stack - 0x1e0 | stack - 0xb0 | stack - 0xc8 | x12 | x15 | x19 | x8 | x9
  unsigned long ***v29; // x19 | x23 | x27
  unsigned long ***v30; // q0 | stack - 0x1b8 | stack - 0x1d0 | stack - 0xc0 | stack - 0xd8 | stack - 0xf8 | x10 | x14 | x19 | x26 | x8 | x9
  unsigned long *v31; // x21
  long v32; // x11 | x22
  unsigned long ****v33; // d0 | stack - 0x158 | stack - 0x1c0 | x0 | x23 | x8 | x9
  unsigned long ***v34; // stack - 0x160 | stack - 0xf8 | x26
  unsigned long v35; // d1 | stack - 0x148 | stack - 0x1b0
  char v36 [16]; // q0 | stack - 0x128 | stack - 0x190
  unsigned long v37; // d0 | stack - 0x118 | stack - 0x180
  unsigned long v38; // q0 | stack - 0x110 | stack - 0x178
  unsigned long v39; // d1 | stack - 0x108 | stack - 0x170
  unsigned long v40; // q1 | stack - 0x100 | stack - 0x168
  unsigned long ***v41; // stack - 0x160 | stack - 0xf8 | x26
  undefined7 v42; // stack - 0x14f
  unsigned long v43; // d1 | stack - 0x148
  char v44; // stack - 0x140
  undefined7 v45; // stack - 0x13f
  long v46; // stack - 0x138 | x24
  char v47; // stack - 0x130 | stack - 0x1e8 | w8
  char v48 [16]; // q0 | stack - 0x128
  unsigned long v49; // d0 | stack - 0x118
  unsigned long v50; // q0 | stack - 0x110
  unsigned long v51; // d1 | stack - 0x108
  unsigned long v52; // q1 | stack - 0x100
  unsigned long ***v53; // stack - 0xf8 | x26
  unsigned long ***v54; // q0 | stack - 0x1b8 | stack - 0x1d0 | stack - 0xc0 | stack - 0xf8 | x14 | x26 | x8 | x9
  long *v55; // stack - 0xb8 | x8
  unsigned long ****v56; // d0 | stack - 0x158 | stack - 0x1c0 | stack - 0x1d8 | stack - 0xb0 | stack - 0xc8 | x15 | x19 | x8
  unsigned long v57; // stack - 0x1e8 | stack - 0xa8 | x2 | x27 | x8
  char v58; // stack - 0x98 | w9
  undefined6 v59; // stack - 0x97
  char v60; // stack - 0x140 | stack - 0x91
  char v61; // stack - 0x90
  undefined6 v62; // stack - 0x8f
  unsigned short v63; // stack - 0x89
  undefined7 v64; // stack - 0x87
  unsigned long v65; // stack - 0x80
  char v66; // stack - 0x78
  undefined7 v67; // stack - 0x77
  
  *(unsigned __int128 *)v7 = *a3;
  *(unsigned __int128 *)v8 = a3[1];
  v60 = SUB161(*(unsigned __int128 *)v7,0xf);
  v59 = SUB166(*(unsigned __int128 *)v7,9);
  v58 = SUB161(*(unsigned __int128 *)v7,8);
  v11 = SUB168(*(unsigned __int128 *)v7,0);
  v64 = SUB167(*(unsigned __int128 *)v8,9);
  v63 = SUB162(*(unsigned __int128 *)v8,7);
  v62 = SUB166(*(unsigned __int128 *)v8,1);
  v61 = SUB161(*(unsigned __int128 *)v8,0);
  v53 = NULL;
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecATINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEjEj4_EINtNtNtNtBR_4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1F_8adapters3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterTBK_BK_EENCINvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB3U_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE17apply_merge_innerB4W_B4W_B4W_Es0_0EECs8hsSsqM5tuH_9delta_app(&v10,&v11);
  v34 = v53;
  v41 = v53;
  v37 = v49;
  v38 = v50;
  v39 = v51;
  v40 = v52;
  v12[0] = v10;
  v35 = v43;
  memcpy(&v36,&v48,0x10);
  v30 = (unsigned long ***)CONCAT71(v42,v14);
  v6 = v10;
  if (v53 <= (unsigned long ***)0x4) {
    v30 = v53;
    v6 = (unsigned long ****)v12;
  }
  v32 = (long)v30 * 0x18;
  v5 = *(unsigned int *)(*a4 + 0x20);
  if (v5) { // branch-flip
    v21 = 0;
    v18 = NULL;
    v1 = (unsigned long *)(*a4 + 0x28);
    v23 = v1;
    do {
      v24 = &v23[2];
      v21 |= (unsigned int)*v23;
      v18 = (unsigned long ***)(v23[1] + (long)v18);
      v23 = v24;
    } while (v24 != &v1[v5 * 2UL]);
    v21 ^= 1;
  }
  else {
    v18 = NULL;
    v21 = 1;
  }
  v29 = (unsigned long ***)0xffffffffffffffff;
  v25 = NULL;
  v27 = v32;
  v28 = v6;
  do {
    if (!v27) goto label_10092345c;
    v22 = &v28[3];
    v4 = *v28;
    v20 = v28[1];
    v29 = (unsigned long ***)((long)v29 + 1);
    v27 -= 0x18;
    v17 = v25 <= v4;
    v25 = v20;
    v28 = v22;
  } while ((v17 && v4 <= v20) && !(v21 & v18 < v20));
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v33 = (unsigned long ****)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8);
  if (!v33)
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *v33 = (unsigned long ***)0x1;
  v33[1] = v29;
  v33[2] = (unsigned long ***)0x1;
  v33[3] = v4;
  v33[4] = v20;
  v33[5] = NULL;
  v33[0xb] = NULL;
  v33[0xc] = (unsigned long ***)0x8;
  v33[0xd] = NULL;
  *(char *)&v33[0xf] = 2;
  *(char *)&v33[0x18] = 2;
  *(char *)&v33[0x1e] = 2;
  v33[0x1f] = v30;
  v33[0x20] = NULL;
  *(char *)&v33[0x21] = 0;
  __RNvMsi_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_22InvalidFragmentLineage3new(&v10,a2,0);
  v9 = v14;
  v28 = v10;
  v59 = (undefined6)((unsigned long)v43 >> 0x10);
  v58 = (char)((unsigned long)v43 >> 8);
  v11 = CONCAT17((char)v43,v42);
  v62 = (undefined6)((undefined7)v45 >> 8);
  v61 = (char)v45;
  v60 = v44;
  v27 = *(long *)(v46 + 0x68);
  if (v27) {
    v31 = (unsigned long *)(*(long *)(v46 + 0x60) + 0x20);
    do {
      if (2 <= *v31)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31[-4],*v31 << 5,8);
      v31 = &v31[5];
      v27 -= 1;
    } while (v27);
  }
  if (*(long *)(v46 + 0x58))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v46 + 0x60),*(long *)(v46 + 0x58) * 0x28,8);
  if ((*(long *)(v46 + 0x28)) && (2 <= *(unsigned long *)(v46 + 0x50)))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v46 + 0x30),*(unsigned long *)(v46 + 0x50) << 5,8);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,0x120,8);
  v18 = v19;
  if (v9 != '\x02') { // branch-flip
    v7[8] = v58;
    *(unsigned long *)v7 = v11;
    memcpy(&v7[9],&v59,6);
    v7[0xf] = v60;
    *(char (*)[16])((long)a0 + 0x11) = *(unsigned __int128 *)v7;
    *(char *)&a0[2] = v9;
    a0[4] = CONCAT62(v62,CONCAT11(v61,v60));
    a0[5] = (unsigned long)v33;
    *(char *)&a0[6] = v47;
    *a0 = 1;
    a0[1] = (unsigned long)v28;
  }
  else {
label_10092345c:
    v13 = NULL;
    if (v30) { // branch-flip
      v27 = 0;
      v28 = v6;
      v18 = NULL;
      do {
        v15 = v27;
        v29 = (unsigned long ***)((long)v28[2] + (long)v18);
        if (CARRY8((unsigned long)v28[2],(unsigned long)v18)) {
          v55 = &v15;
          v16 = v6;
          v54 = v30;
          v56 = v28;
          v57 = a2;
          __RNCINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan10apply_editNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1r_Es_0Cs8hsSsqM5tuH_9delta_app(&v11,&v16);
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v61,CONCAT16(v60,v59));
          *(unsigned long *)((long)a0 + 0x19) = CONCAT26(v63,v62);
          *(unsigned long *)&v8[7] = v65;
          memcpy(&v8,&v64,7);
          v8[0xf] = v66;
          *(char (*)[16])((long)a0 + 0x21) = *(unsigned __int128 *)v8;
          a0[6] = CONCAT71(v67,v66);
          *(char *)&a0[2] = v58;
          *a0 = 1;
          a0[1] = v11;
          if ((unsigned long ***)0x5 <= v13)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,(long)v13 << 5,8);
          v34 = v41;
          if (v41 <= (unsigned long ***)0x4)
            return;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[0],(long)v34 * 0x18,8); // return-dupe
          return;
        }
        v25 = *v28;
        v4 = v28[1];
        v22 = v10;
        if (v13 <= (unsigned long ***)0x4)
          v22 = (unsigned long ****)&v10;
        v2 = 8;
        v3 = v13;
        v20 = (unsigned long ***)&v14;
        if (v13 <= (unsigned long ***)0x4) {
          v2 = 0x80;
          v3 = (unsigned long ***)0x4;
          v20 = (unsigned long ***)&v13;
        }
        v26 = *(unsigned long ****)((long)&v10 + v2);
        if (v26 == v3) {
          __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecATINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEBJ_Ej4_E21reserve_one_uncheckedCs8hsSsqM5tuH_9delta_app(&v10);
          v26 = (unsigned long ***)CONCAT71(v42,v14);
          v20 = (unsigned long ***)&v14;
          v22 = v10;
        }
        v28 = &v28[3];
        v22 = &v22[(long)v26 * 4];
        *v22 = v25;
        v22[1] = v4;
        v22[2] = v18;
        v22[3] = v29;
        *v20 = (unsigned long **)((long)*v20 + 1);
        v27 += 1;
        v32 -= 0x18;
        v18 = v29;
      } while (v32);
      v18 = (unsigned long ***)CONCAT71(v42,v14);
      v30 = v13;
      v33 = v10;
    }
    else {
      v30 = NULL;
    }
    v6 = v33;
    if (v30 <= (unsigned long ***)0x4) {
      v18 = v30;
      v6 = (unsigned long ****)&v10;
    }
    __RINvNtNtCs3D23YHuNlAj_7deltadb14fragment_index9edit_plan17apply_ranged_editNtNtB6_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorB1w_ECs8hsSsqM5tuH_9delta_app(a0,a1,a4,a2,v6,v18,0);
    if ((unsigned long ***)0x5 <= v30) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,(long)v30 << 5,8);
      if (v34 <= (unsigned long ***)0x4)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[0],(long)v34 * 0x18,8);
      return;
    }
  }
  if (v34 <= (unsigned long ***)0x4)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[0],(long)v34 * 0x18,8);
  return;
}
