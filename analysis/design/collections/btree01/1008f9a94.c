// Generated c pseudocode; not original source.
// Address: 0x1008f9a94; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtB7_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB5_11BTreeNodeIdEINtB19_18CowBTreeMapSummaryB1L_ENtNtB7_9allocator12ArcAllocatorE6insertCs8hsSsqM5tuH_9delta_app(unsigned long *a0,char (*a1)[16]) // return-dupe x4
{
  unsigned long *v1; // x21 | x24
  unsigned int v2; // w23 | w9
  char v3 [16]; // q0 | ram 0x106fed4f0 | stack - 0x151 | stack - 0x171 | stack - 0x178 | stack - 0x860
  undefined7 v4; // stack - 0x178
  undefined8 v5; // stack - 0x7d8 | stack - 0x8b8 | x21
  unsigned long *******v6; // stack - 0x800 | x0 | x19 | x20
  char v7 [16]; // q0 | ram 0x106fe7050 | stack - 0x840
  unsigned long *******v8; // d0 | stack - 0x140 | stack - 0x160 | stack - 0x180 | stack - 0x7f0 | stack - 0x7f8 | stack - 0x800 | x0 | x19 | x20 | x23 | x24 | x25 | x8
  char v9 [16]; // q0 | stack - 0x7a0 | stack - 0x7d8 | stack - 0x7e0 | stack - 0x8b0 | stack - 0x8b8 | x0 | x19 | x21 | x26 | x8
  unsigned long *******v10; // d0 | stack - 0x160 | stack - 0x180 | x8
  long v11; // stack - 0x7c0 | x21 | x8
  unsigned long ******v12; // stack - 0x168 | x1 | x9
  unsigned long v13 [19]; // stack - 0xf8
  unsigned long v14; // stack - 0x788
  unsigned long v15 [32]; // stack - 0x280
  unsigned int v16 [2]; // stack - 0x288 | stack - 0x790 | w27
  unsigned int v17 [2]; // stack - 0x288 | stack - 0x790 | w27
  unsigned long ******v18; // stack - 0x7a8 | x8
  char v19; // stack - 0x780
  long v20; // stack - 0x77f
  long v21 [157]; // stack - 0x770
  char v22; // cy | tmpcy
  char v23; // tmpzr | zr
  bool v24; // tmpzr | zr
  unsigned long *****v25; // tmp_ldxn | x8
  unsigned long ******v26; // stack - 0x7d0 | stack - 0x7e8 | stack - 0x8a8 | tmp_ldxn | x10 | x11 | x20 | x8
  undefined8 v27; // stack - 0x7e0 | stack - 0x8b0 | x0 | x20 | x22 | x8
  long v28; // stack - 0x7b0 | stack - 0x7c0 | stack - 0x7d8 | tmp_ldxn | x0 | x21 | x22 | x27 | x8
  unsigned long *v29; // x0 | x21 | x23 | x24
  unsigned long *v30; // x0 | x19 | x21 | x24
  unsigned long ******v31; // stack - 0x160 | stack - 0x168 | stack - 0x798 | stack - 0x880 | x1 | x10 | x12 | x22
  unsigned long v32; // x1
  unsigned long v33; // x1
  long *v34; // stack - 0x110 | stack - 0x7b8 | x10 | x20 | x24 | x8
  unsigned long v35; // x8
  unsigned long *******v36; // stack - 0x140 | stack - 0x158 | stack - 0x7f8 | x24 | x8
  unsigned long v37; // x8
  unsigned long *******v38; // x8
  char v39; // w14 | w9
  char v40; // w9
  unsigned long ******v41; // stack - 0x870 | stack - 0x8a8 | x8 | x9
  long v42; // x12 | x9
  unsigned long ******v43; // x10
  unsigned long *v44; // x10 | x11 | x28
  unsigned long ******v45; // x10
  unsigned long ******v46; // x10
  unsigned long ******v47; // x10
  unsigned long *v48; // x10 | x11
  long v49; // x11
  unsigned long ******v50; // stack - 0x880 | x10 | x12
  unsigned long v51; // stack - 0x7e0 | stack - 0x878 | x20 | x21 | x26 | x8
  unsigned long v52; // stack - 0x878 | x10 | x21 | x26 | x8
  long *v53; // stack - 0x108 | stack - 0x7b8 | x0 | x10 | x20 | x21 | x24 | x8
  long v54; // x22
  unsigned long v55; // x23 | x9
  long *v56; // x24
  unsigned long *******v57; // stack - 0x140 | stack - 0x160 | stack - 0x7f0 | stack - 0x7f8 | stack - 0x800 | x0 | x19 | x20 | x23 | x24 | x25
  unsigned long ******v58; // stack - 0x888 | x27
  unsigned long *v59; // x0 | x19 | x28 | x5
  char v60 [16]; // q1 | stack - 0x830
  char v61 [16]; // q2 | stack - 0x820
  unsigned long v62; // stack - 0x810 | x8
  unsigned long *******v63; // stack - 0x7f8 | x24
  unsigned long *******v64; // stack - 0x150 | stack - 0x7f0 | x23 | x9
  unsigned long ******v65; // stack - 0x7e8 | x11
  unsigned long ******v66; // stack - 0x798 | stack - 0x7d0 | x20 | x8
  long *v67; // stack - 0x7b8 | x20 | x24 | x8
  long v68; // stack - 0x7b0 | x22 | x8
  long v69; // stack - 0x7a0 | x8
  unsigned long ******v70; // stack - 0x798 | stack - 0x7d0 | x22 | x8
  undefined7 v71; // stack - 0x178
  char v72; // stack - 0x151 | stack - 0x171
  undefined7 v73; // stack - 0x150 | stack - 0x170
  char v74; // stack - 0x158 | w14 | w9
  undefined6 v75; // stack - 0x157
  char v76; // stack - 0x151 | stack - 0x171
  undefined7 v77; // stack - 0x150 | stack - 0x170
  char v78; // stack - 0x149
  unsigned long v79; // stack - 0x148 | x11
  unsigned long *******v80; // stack - 0x140 | stack - 0x7f0 | stack - 0x7f8 | x23 | x24 | x25 | x8
  char v81 [16]; // q0 | ram 0x106fed4f0 | stack - 0x138 | stack - 0x860
  unsigned long v82; // stack - 0x118 | x9
  long *v83; // stack - 0x110 | x10 | x8
  long *v84; // stack - 0x108 | x0 | x10 | x8
  unsigned int v85; // stack - 0x100 | w23
  
  *(unsigned __int128 *)v60 = *a1;
  *(unsigned __int128 *)v61 = a1[1];
  memcpy(&v7,&dat_106fe7050,0x10);
  v62 = *(unsigned long *)a1[2];
  v27 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtB7_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB15_11BTreeNodeIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(a0[0x11]);
  v59 = NULL;
  if (*a0 != 2)
    v59 = a0;
  v8 = (unsigned long *******)&a0[7];
  __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB6_11BTreeNodeIdENtNtB8_9allocator12ArcAllocatorE11extend_withNCNvMsr_B6_INtB6_14BTreeCursorMutB11_INtB14_18CowBTreeMapSummaryB1G_EB2D_E20extend_with_iterator0ECs8hsSsqM5tuH_9delta_app(&v6,v27,&a0[0x13],*(unsigned int *)&a0[0x12],v7,v59,&v8);
  v22 = v64 != NULL;
  v23 = v64 == (unsigned long *******)0x1;
  v57 = v63;
  if (v64 <= (unsigned long *******)0x1)
    v57 = v64;
  if (v57) {
    v51 = (long)v57 + 1;
    v52 = v51 * 8;
    v24 = v51 >> 0x3d != 0;
    v22 = v24 || 0x7ffffffffffffff7 < v52;
    v23 = !v24 && v52 == 0x7ffffffffffffff8;
    if (!v24 && v52 <= 0x7ffffffffffffff8) {
      if (v52) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v27 = 8;
        v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v52,8);
        if (!v28) goto label_1008f9b44;
      }
      else {
        v51 = 0;
        v28 = 8;
      }
      *(unsigned long *)&v9[8] = v28;
      *(unsigned long *)v9 = v51;
      v66 = NULL;
      v53 = *(long **)a0[0x11];
      v28 = *v53;
      *v53 = v28 + 1;
      if (v28 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x1008fa2c0))(); // jump-as-call, return-dupe
        return;
      }
      if (!v51)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(v9);
      *(long **)*(unsigned long *)&v9[8] = v53;
      v66 = (unsigned long ******)0x1;
      v36 = NULL;
      if (v64 <= (unsigned long *******)0x1) {
        v64 = NULL;
        v36 = v63;
      }
      v8 = v6;
      v76 = (char)((unsigned long)v36 >> 0x38);
      v75 = (undefined6)((unsigned long)v36 >> 8);
      v74 = (char)v36;
      v78 = (char)((unsigned long)v64 >> 0x38);
      v77 = SUB87(v64,0);
      v79 = 0;
      v80 = v57;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec11spec_extendINtB4_3VecINtNtCs2EvyNBZUBuT_17delta_collections9allocator7ArcNodeINtNtBW_5btree9BTreeNodeINtNtBW_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB1O_11BTreeNodeIdENtBU_12ArcAllocatorEEEINtB2_10SpecExtendBR_INtCsbBzRLphz2l6_8smallvec8IntoIterABR_j1_EE11spec_extendCs8hsSsqM5tuH_9delta_app(v9,&v8);
      memcpy(&v3,&dat_106fed4f0,0x10);
      v11 = 0;
      v67 = (long *)0x8;
      v68 = 0;
      if ((unsigned long ******)0x2 <= v66) {
        v57 = (unsigned long *******)&v10;
        v26 = v65;
        do {
          v28 = v68;
          v58 = (unsigned long ******)((long)v66 + 0x1fUL >> 5);
          v51 = 0;
          if (v58)
            v51 = (unsigned long)v66 / (unsigned long)v58;
          v50 = (unsigned long ******)((long)v66 - v51 * (long)v58);
          if (v66 <= v26) { // branch-flip
            v26 = (unsigned long ******)((long)v58 - 1);
            v52 = v51;
          }
          else {
            v52 = v51 + 1;
            v55 = (long)v26 - (long)(unsigned long ******)((long)v50 * v52);
            if ((unsigned long ******)((long)v50 * v52) <= v26) { // branch-flip
              if (v66 < v58)
                __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const23panic_const_div_by_zero(0x10953b6c8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              v52 = 0;
              if (v51)
                v52 = v55 / v51;
              v26 = (unsigned long ******)(v52 + (long)v50);
              v52 = v55 - v52 * v51;
            }
            else {
              v41 = NULL;
              if (v52)
                v41 = (unsigned long ******)((unsigned long)v26 / v52);
              v52 = (long)v26 - (long)v41 * v52;
              v26 = v41;
            }
          }
          if (v68 == v11)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(&v11);
          v41 = NULL;
          v67[v28] = v52;
          v68 = v28 + 1;
          v18 = NULL;
          v27 = *(unsigned long *)v9;
          v5 = *(unsigned long *)&v9[8];
          v1 = (unsigned long *)(*(unsigned long *)&v9[8] + v66 * 8);
          v69 = 8;
          v70 = NULL;
          v30 = (unsigned long *)*(unsigned long *)&v9[8];
          do {
            v52 = v51;
            if (v41 < v50)
              v52 = v51 + 1;
            if (*a0 != 2) { // branch-flip
              v28 = 0x50;
              if (!(*a0 & 1))
                v28 = 0x10;
              v54 = *(long *)(a0[1] + v28);
              *(unsigned long *******)(a0[1] + v28) = (unsigned long ******)(v54 + 1U);
              v31 = (unsigned long ******)(v54 + 1U);
            }
            else {
              v54 = 0;
              v31 = v50;
            }
            v17[0] = 0;
            v16[0] = 0;
            if (v52) {
              v17[0] = 0;
              v16[0] = 0;
              v28 = 0;
              v29 = v30;
              do {
                if (v29 == v1) {
                  v30 = v1;
                  break;
                }
                v30 = &v29[1];
                v59 = (unsigned long *)*v29;
                if (*a0 != 2) { // branch-flip
                  v31 = (unsigned long ******)v59[3];
                  v53 = (long *)a0[1];
                  if (*a0 != 1) {
                    __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtB7_5btree11BTreeNodeIdB1a_NtNtB7_9allocator12ArcAllocatorE6insertCs8hsSsqM5tuH_9delta_app(v53,v31,v54);
                    v31 = v43;
                    goto label_1008f9e24;
                  }
                  v34 = (long *)v53[4];
                  v12 = v31; // branch-flip
                  if (v53[1]) {
                    if (v34) goto label_1008fa220;
                    v82 = 0;
                    v34 = &v53[1];
                  }
                  else {
                    v82 = 1;
                    if (!v34)
                      v82 = 2;
                  }
                  v85 = 0;
                  v78 = 0;
                  v77 = 0;
                  v79 = 0;
                  memcpy(&v81,&v3,0x10);
                  v8 = NULL;
                  v10 = &v12;
                  v83 = v34;
                  v84 = v53;
                  __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtB8_13cow_btree_map16CowBTreeMapEntryNtB6_11BTreeNodeIdB1M_EINtB1a_18CowBTreeMapSummaryB1M_ENtNtB8_9allocator12ArcAllocatorE4seekINtB1a_15CowBTreeMapSeekB1M_EECs8hsSsqM5tuH_9delta_app(&v8,&v10,0);
                  v55 = v85;
                  if (!v85) {
label_1008fa1fc:
                    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778d3a2,0x28,0x10953b068);
                    goto label_1008fa214;
                  }
                  v42 = v55 << 3;
                  v53 = v84;
                  v44 = v13;
                  while( true ) {
                    v49 = *v53;
                    v48 = &v44[1];
                    v35 = *v44;
                    v32 = *(unsigned int *)(v49 + 0x328);
                    if (*(unsigned int *)(v49 + 0x10) & 1) break;
                    if (v32 <= v35) goto label_1008fa238;
                    v53 = (long *)(v49 + v35 * 8 + 0x330);
                    v42 -= 8;
                    v44 = v48;
                    if (!v42) goto label_1008fa1fc;
                  }
                  if ((v32 <= v35) || (*(unsigned long *******)(v49 + v35 * 0x10 + 0x330) != v12)) {
                    __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtB7_13cow_btree_map16CowBTreeMapEntryNtB5_11BTreeNodeIdB1L_EINtB19_18CowBTreeMapSummaryB1L_ENtNtB7_9allocator12ArcAllocatorE6insertCs8hsSsqM5tuH_9delta_app(&v8,v12,v54);
                    v2 = *(unsigned int *)&v59[4];
                    v31 = v46;
                    goto label_1008f9e28;
                  }
                  __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtB8_13cow_btree_map16CowBTreeMapEntryNtB6_11BTreeNodeIdB1G_ENtNtB8_9allocator12ArcAllocatorE11update_withNCNvMs6_B14_INtB14_11CowBTreeMapB1G_B1G_B23_E6inserts_0ECs8hsSsqM5tuH_9delta_app(__RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtB7_13cow_btree_map16CowBTreeMapEntryNtB15_11BTreeNodeIdB25_ENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(v84),v13,v55,&v10,v54);
                  v2 = *(unsigned int *)&v59[4];
                  v31 = v45;
                  if (v2) goto label_1008f9e2c;
label_1008f9f7c:
                  v36 = NULL;
                  v39 = '\x02';
                }
                else {
label_1008f9e24:
                  v2 = *(unsigned int *)&v59[4];
label_1008f9e28:
                  if (!v2) goto label_1008f9f7c;
label_1008f9e2c:
                  v36 = NULL;
                  v42 = v2 * 0x28UL;
                  v39 = '\x02';
                  v44 = v59;
                  do {
                    v48 = &v44[5];
                    if (*(char *)&v44[6] != '\x02') {
                      v31 = (unsigned long ******)*v48;
                      v8 = *(unsigned long ********)((long)v44 + 0x31);
                      v75 = (undefined6)((unsigned long)*(unsigned long *)((long)v44 + 0x39) >> 8);
                      v74 = (char)*(unsigned long *)((long)v44 + 0x39);
                      v77 = (undefined7)(v44[8] >> 8);
                      v76 = (char)v44[8];
                      v39 = *(char *)&v44[6];
                    }
                    v36 = (unsigned long *******)(v44[9] + (long)v36);
                    v42 -= 0x28;
                    v44 = v48;
                  } while (v42);
                }
                v4 = CONCAT61(v75,v74);
                v10 = v8;
                v73 = v77;
                v72 = v76;
                v71 = v4;
                if (v28 == 0x20) goto label_1008fa254;
                (&v14)[v28 * 5] = (unsigned long)v31;
                (&v19)[v28 * 0x28] = v39;
                (&v20)[v28 * 5] = (long)v8;
                *(unsigned long *)((long)v21 + v28 * 0x28 + -7) = CONCAT17(v76,v4);
                v15[v28] = (unsigned long)v59;
                v21[v28 * 5] = CONCAT71(v77,v76);
                v21[v28 * 5 + 1] = (long)v36;
                v28 += 1;
                v16[0] = (unsigned int)v28;
                v52 -= 1;
                v29 = v30;
                v17[0] = v16[0];
              } while (v52);
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v29 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8);
            if (!v29) {
label_1008fa214:
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa30);
label_1008fa220:
              __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x109536de0);
              v32 = v33;
              v35 = v37;
label_1008fa238:
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v35,v32,0x10953b050);
              goto label_1008fa248;
            }
            *v29 = 1;
            v29[1] = 1;
            v29[2] = 0;
            v29[3] = v54;
            memcpy(&v29[4],v16,0x508);
            memcpy(&v29[0xa5],v17,0x108);
            v31 = v70;
            if (v70 == v18)
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakINtNtCs8Mbv00yxnRz_4core4cell7RefCellINtNtCs3D23YHuNlAj_7deltadb5patch5PatchjEEEE8grow_oneB1I_(&v18);
            v41 = (unsigned long ******)((long)v41 + 1);
            *(unsigned long **)(v69 + (long)v31 * 8) = v29;
            v70 = (unsigned long ******)((long)v31 + 1);
          } while (v41 != v58);
          *(unsigned long *)&v9[8] = v69;
          *(unsigned long *)v9 = (unsigned long)v18;
          v66 = v70;
          if ((long)v1 - (long)v30) {
            v51 = (unsigned long)((long)v1 - (long)v30) >> 3;
            do {
              v28 = *(long *)*v30;
              *(long *)*v30 = v28 + -1;
              LORelease();
              if (v28 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2h_(v30);
              }
              v30 = &v30[1];
              v51 -= 1;
            } while (v51);
          }
          if (v27)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v27 << 3,8);
        } while ((unsigned long ******)0x1 < v66);
      }
      if (!v66) {
label_1008fa248:
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10953ad80);
        v31 = v47;
        v39 = v40;
label_1008fa254:
        v74 = v39;
        memcpy(&v3[8],&v71,7);
        *(unsigned long *)v3 = (unsigned long)v10;
        v3[0xf] = v72;
        *(char (*)[16])((long)v57 + 0x29) = *(unsigned __int128 *)v3;
        v79 = *(unsigned long *)((long)v57 + 0xf);
        v8 = (unsigned long *******)v31;
        v80 = v36;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuetitlebar-statustitlebar-status-spinnertitlebar-status-cancel",0x2b,&v8,0x109538ec8,0x10953adb0);
label_1008fa294:
        v8 = v57;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuetitlebar-statustitlebar-status-spinnertitlebar-status-cancel",0x2b,&v8,0x109539aa8,0x10953ad98);
        (*(void *)SoftwareBreakpoint(1,0x1008fa2c0))();
        return;
      }
      v66 = NULL;
      v27 = *(unsigned long *)*(unsigned long *)&v9[8];
      v30 = (unsigned long *)a0[0x11];
      v53 = (long *)*v30;
      v28 = *v53;
      *v53 = v28 + -1;
      LORelease();
      if (v28 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2h_(v30);
      }
      v53 = v67;
      v28 = v11;
      *(unsigned long *)a0[0x11] = v27;
      if (v68) {
        v54 = v68 << 3;
        v2 = *(unsigned int *)&a0[0x12];
        v34 = v67;
        do {
          v56 = &v34[1];
          v57 = (unsigned long *******)*v34;
          if (v2 == 0x10) goto label_1008fa294;
          memmove(&a0[0x14],&a0[0x13],(unsigned long)v2 << 3);
          a0[0x13] = (unsigned long)v57;
          v2 += 1;
          *(unsigned int *)&a0[0x12] = v2;
          v54 -= 8;
          v34 = v56;
        } while (v54);
      }
      if (v28)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v28 << 3,8);
      if (v66) {
        v30 = (unsigned long *)*(unsigned long *)&v9[8];
        v26 = v66;
        do {
          v28 = *(long *)*v30;
          *(long *)*v30 = v28 + -1;
          LORelease();
          if (v28 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2h_(v30);
          }
          v30 = &v30[1];
          v26 = (unsigned long ******)((long)v26 - 1);
        } while (v26);
      }
      if (!(unsigned long *******)*(unsigned long *)v9)
        return;
      v6 = (unsigned long *******)*(unsigned long *)&v9[8];
      v64 = (unsigned long *******)*(unsigned long *)v9;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,(long)v64 << 3,8); // return-dupe
      return;
    }
    v27 = 0;
label_1008f9b44:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v27,v52);
  }
  if (!(bool)v22 || (bool)v23) {
    if (!v64)
      return;
    v26 = *v6;
    *v6 = (unsigned long ******)((long)v26 + -1);
    LORelease();
    if (v26 != (unsigned long ******)0x1)
      return;
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2h_(&v6);
    return;
  }
  if (v63) {
    v57 = v6;
    v36 = v63;
    do {
      v25 = **v57;
      **v57 = (unsigned long *****)((long)v25 + -1);
      LORelease();
      if (v25 == (unsigned long *****)0x1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2h_(v57);
      }
      v57 = &v57[1];
      v36 = (unsigned long *******)((long)v36 + -1);
    } while (v36);
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,(long)v64 << 3,8);
  return;
}
