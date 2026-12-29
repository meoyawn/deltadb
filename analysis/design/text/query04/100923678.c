// Generated c pseudocode; not original source.
// Address: 0x100923678; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE12join_aliasesB1q_ECs8hsSsqM5tuH_9delta_app(long *a0,unsigned long *a1)
{
  char (*v1)[16]; // tmp
  char v2 [16]; // q0 | stack - 0x180 | stack - 0x188 | stack - 0x2b8
  char v3 [16]; // q0 | stack - 0x180 | stack - 0x188 | stack - 0x2b8
  char v4 [16]; // q0 | q1 | stack - 0x180 | stack - 0x260 | stack - 0x2a8 | stack - 0x2b0 | x1:x0
  undefined7 v5; // tmp
  char (*v6)[16]; // tmp
  long v7; // stack - 0x570 | stack - 0x588 | x26
  char v8; // stack - 0x150 | stack - 0x160 | w11
  long v9; // d0 | stack - 0x1a0 | stack - 0x2e0 | x10 | x11
  char *v10; // stack - 0x558 | x10 | x8
  long v11; // stack - 0x570 | stack - 0x588 | x26
  char v12 [17]; // stack - 0x71
  long v13; // d0 | stack - 0x2e0 | stack - 0x360 | x11
  long v14; // d0 | stack - 0x2e0 | stack - 0x360
  unsigned long v15 [16]; // stack - 0x3e8
  char v16 [16]; // q0 | stack - 0x260
  long *v17; // q1 | stack - 0x188 | stack - 0x2c8 | stack - 0x348 | x8
  bool v18; // tmpzr | zr
  unsigned long v19; // x0 | x19 | x8
  unsigned long v20; // x1
  long *v21; // stack - 0x3f8 | stack - 0x550 | x10 | x8 | x9
  long v22; // tmp_ldxn | x0 | x8
  unsigned long *v23; // stack - 0x198 | stack - 0x578 | x1 | x19 | x23 | x8 | x9
  unsigned long *v24; // x19 | x9
  unsigned long *v25; // x9
  long v26; // x10 | x8
  char (*v27)[16]; // stack - 0x568 | x20 | x21
  char (*v28)[16]; // stack - 0x568 | x20 | x21
  long *v29; // stack - 0x560 | x22
  unsigned long *v30; // x22
  char (*v31)[16]; // x24
  long *v32; // stack - 0x438 | stack - 0x580 | x0 | x25 | x9
  unsigned long v33; // q0 | q1 | stack - 0x1b0 | stack - 0x1d8
  char (*v34)[16]; // stack - 0x568 | x20
  long *v35; // stack - 0x560 | x22
  long *v36; // stack - 0x550 | x8 | x9
  char v37; // stack - 0x4f0
  char v38; // stack - 0x490
  long *v39; // stack - 0x438 | x0 | x25
  unsigned long v40; // stack - 0x430
  unsigned long v41; // stack - 0x410
  char v42; // stack - 0x400
  long *v43; // stack - 0x3f8 | x10 | x9
  unsigned int v44; // stack - 0x3f0 | w8
  unsigned int v45; // stack - 0x26e | stack - 0x368 | w10 | w8
  unsigned short v46; // stack - 0x26a | stack - 0x364 | w8 | w9
  unsigned long *v47; // q0 | stack - 0x2d8 | stack - 0x358
  unsigned long *v48; // d1 | stack - 0x2d0 | stack - 0x350
  long *v49; // q1 | stack - 0x2c8 | stack - 0x348
  char v50 [16]; // d0 | q0 | stack - 0x338 | stack - 0x340
  unsigned long v51; // d1 | stack - 0x2b0 | stack - 0x330
  unsigned long v52; // q1 | stack - 0x2a8 | stack - 0x328
  unsigned long v53; // d0 | stack - 0x230 | stack - 0x2a0 | stack - 0x320 | x8
  long v54; // d0 | q0 | stack - 0x228 | stack - 0x298 | stack - 0x318
  unsigned long v55; // d1 | q0 | stack - 0x220 | stack - 0x290 | stack - 0x310
  unsigned long v56; // d0 | q1 | stack - 0x218 | stack - 0x288 | stack - 0x308
  unsigned long v57; // d0 | q0 | stack - 0x210 | stack - 0x280 | stack - 0x300
  unsigned long v58; // q0 | stack - 0x208 | stack - 0x278 | stack - 0x2f8 | x8
  char v59; // stack - 0x270 | stack - 0x2f0 | w8 | w9
  unsigned long *v60; // q0 | stack - 0x2d8 | stack - 0x358 | x9
  unsigned long *v61; // d1 | stack - 0x2d0 | stack - 0x350
  unsigned long *v62; // d0 | stack - 0x190 | stack - 0x2c0 | x12
  unsigned long v63; // q0 | stack - 0x188 | stack - 0x2b8 | stack - 0x338
  unsigned long v64; // d1 | stack - 0x2b0 | stack - 0x330
  unsigned long v65; // q1 | stack - 0x2a8 | stack - 0x328
  unsigned long v66; // d0 | stack - 0x160 | stack - 0x170 | stack - 0x230 | stack - 0x2a0 | stack - 0x320 | x8 | x9
  long v67; // d0 | q0 | stack - 0x158 | stack - 0x168 | stack - 0x228 | stack - 0x298 | stack - 0x318 | x11
  unsigned long v68; // d1 | q0 | stack - 0x150 | stack - 0x160 | stack - 0x220 | stack - 0x290 | stack - 0x310
  unsigned long v69; // d0 | q1 | stack - 0x218 | stack - 0x288 | stack - 0x308
  unsigned long v70; // d0 | q0 | stack - 0x210 | stack - 0x280 | stack - 0x300
  unsigned long v71; // q0 | stack - 0x148 | stack - 0x208 | stack - 0x278 | stack - 0x2f8 | x8 | x9
  char v72; // stack - 0x270 | stack - 0x2f0 | w8 | w9
  unsigned char v73; // stack - 0x26f | w8
  unsigned int v74; // stack - 0x26e | stack - 0x368 | w10 | w8
  unsigned short v75; // stack - 0x26a | stack - 0x364 | w8 | w9
  unsigned long *v76; // stack - 0x250
  unsigned long v77; // q0 | stack - 0x248 | stack - 0x338
  char v78 [16]; // q1 | stack - 0x240
  unsigned long v79; // d0 | stack - 0x230 | stack - 0x2a0 | stack - 0x320 | x8
  long v80; // d0 | q0 | stack - 0x228 | stack - 0x298 | stack - 0x318
  unsigned long v81; // d1 | q0 | stack - 0x220 | stack - 0x290 | stack - 0x310
  unsigned long v82; // d0 | q1 | stack - 0x218 | stack - 0x288 | stack - 0x308
  unsigned long v83; // d0 | q0 | stack - 0x210 | stack - 0x280 | stack - 0x300
  unsigned long v84; // q0 | stack - 0x208 | stack - 0x278 | stack - 0x2f8 | x8
  unsigned long *v85; // d0 | stack - 0x1f0 | x9
  char v86; // stack - 0x1e8 | w12
  undefined7 v87; // stack - 0x1e7
  char v88; // stack - 0x1e0
  undefined7 v89; // stack - 0x1df
  char v90; // stack - 0x1d8
  int v91; // stack - 0x1d7 | w16
  undefined3 v92; // stack - 0x1d3
  unsigned long v93; // stack - 0x1d0 | w9 | x10
  long v94; // d0 | stack - 0x1c8 | x10
  char v95; // stack - 0x1c0 | w10
  undefined7 v96; // stack - 0x1bf
  char v97; // stack - 0x1b8
  undefined7 v98; // stack - 0x1b7
  char v99; // stack - 0x1b0
  int v100; // stack - 0x1af | w14
  undefined3 v101; // stack - 0x1ab
  unsigned long v102; // stack - 0x1a8 | w10 | x11
  unsigned long *v103; // q0 | stack - 0x198 | stack - 0x2d8 | x8 | x9
  unsigned long *v104; // d0 | d1 | stack - 0x190 | stack - 0x2c0 | stack - 0x2d0 | x12 | x8
  unsigned int v105; // stack - 0x188 | w9
  unsigned int v106; // stack - 0x184
  char v107; // stack - 0x180
  long v108; // stack - 0x17f | x12 | x15
  int v109; // stack - 0x177 | w17
  undefined3 v110; // stack - 0x173
  char v111 [16]; // d0 | q0 | q1 | stack - 0x158 | stack - 0x160 | stack - 0x168 | stack - 0x170 | stack - 0x298 | stack - 0x2a0 | stack - 0x2a8 | stack - 0x2b0 | x11 | x9
  char v112; // stack - 0x150 | stack - 0x160 | stack - 0x170 | w11 | w12
  undefined7 v113; // stack - 0x15f
  char v114; // stack - 0x158
  undefined7 v115; // stack - 0x157
  char v116; // stack - 0x150 | stack - 0x160 | w11
  int v117; // stack - 0x14f | w15
  undefined3 v118; // stack - 0x14b
  unsigned long v119; // q0 | q1 | stack - 0x148 | stack - 0x278 | stack - 0x288 | w11 | x9
  unsigned long v120; // d0 | stack - 0x140 | stack - 0x280
  unsigned long v121; // q0 | stack - 0x138 | stack - 0x148 | stack - 0x278 | x9
  unsigned long v122; // stack - 0x130 | x8
  
  v23 = (unsigned long *)a1[0xe];
  if (a1[0xb]) { // branch-flip
    if (v23) {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0);
      goto label_100923c24;
    }
    v9 = 0;
    v23 = &a1[0xb];
  }
  else {
    v9 = 1;
    if (!v23)
      v9 = 2;
  }
  v104 = &a1[10];
  v105 = 0;
  v103 = v23;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(&v9);
  memcpy(&v10,&v9,0x120);
  v40 = 0;
  v41 = 0;
  v39 = a0;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtBZ_5delta7DeltaIdEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtB2F_6cloned6ClonedINtNtNtB2H_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB4z_5BTreeBU_NtNtB4B_9allocator12ArcAllocatorE4iter0EEBK_NCINvMs6_BX_INtBX_13FragmentIndexB1Q_B5u_E14insert_aliasesB3w_E0EE9from_iterCs8hsSsqM5tuH_9delta_app(&v11,&v10);
  v10 = v12;
  v23 = a1;
  v27 = v34;
  v29 = v35;
  v32 = a0;
  if ((long *)0x2 <= v35) goto label_100923bf4;
  while( true ) {
    while( true ) {
      v7 = v11;
      v21 = (long *)v32[0xe];
      if (!v32[0xb]) break;
      a1 = v23;
      a0 = v32;
      if (!v21) {
        v10 = NULL;
        v21 = &v32[0xb];
        goto label_100923754;
      }
label_100923c24:
      *(unsigned __int128 *)v4 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x109536de0);
      v20 = SUB168(*(unsigned __int128 *)v4,8);
      v19 = SUB168(*(unsigned __int128 *)v4,0);
label_100923c3c:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v19,v20,0x10953b050);
label_100923c48:
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB14_5delta7DeltaIdENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtB12_8AliasKeyB1V_ENvMsx_B12_BZ_3keyE0INtNtB2q_3vec3VecBZ_EEB14_(v27,v29,&v10);
      v23 = a1;
      v32 = a0;
    }
    v10 = (char *)0x1;
    if (!v21)
      v10 = (char *)0x2;
label_100923754:
    v43 = &v32[10];
    v44 = 0;
    v37 = 2;
    v38 = 2;
    v42 = 0xff;
    v31 = (char (*)[16])((long)v27 + (long)v29 * 0x78);
    v28 = v27;
    v36 = v21;
    if (!v29) {
label_100923b38:
      v19 = (long)v31 - (long)v28;
      if (v19) {
        v19 /= 0x78;
        v30 = (unsigned long *)&v28[1][8];
        do {
          v21 = (long *)*v30;
          if (v21) {
            v22 = *v21;
            *v21 = v22 + -1;
            LORelease();
            if (v22 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(v30);
            }
          }
          v30 = &v30[0xf];
          v19 -= 1;
        } while (v19);
      }
label_100923b98:
      if (v7)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v7 * 0x78,8);
      __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE30join_distinct_merge_insertionsB1q_ECs8hsSsqM5tuH_9delta_app(v32,v23);
      return;
    }
    a0 = &v13;
    v29 = &v14;
    a1 = v15;
    while( true ) {
      v53 = *(unsigned long *)v28[4];
      v54 = *(long *)&v28[4][8];
      v55 = *(unsigned long *)v28[5];
      v56 = *(unsigned long *)&v28[5][8];
      v57 = *(unsigned long *)v28[6];
      v58 = *(unsigned long *)&v28[6][8];
      v59 = v28[7][0];
      v14 = *(long *)*v28;
      v47 = *(unsigned long **)&(*v28)[8];
      *(unsigned __int128 *)v4 = *v28;
      v48 = *(unsigned long **)v28[1];
      v49 = *(long **)&v28[1][8];
      *(unsigned __int128 *)v50 = v28[2];
      v1 = &v28[3];
      v51 = *(unsigned long *)*v1;
      v52 = *(unsigned long *)&v28[3][8];
      v6 = &v28[7];
      v46 = *(unsigned short *)&v28[7][6];
      v45 = *(unsigned int *)&v28[7][2];
      v28 = (char (*)[16])&v28[7][8];
      if ((*v6)[1] == 2) goto label_100923b38;
      v62 = (unsigned long *)*(unsigned long *)v50;
      v63 = *(unsigned long *)&v50[8];
      v76 = (unsigned long *)*(unsigned long *)v50;
      v77 = *(unsigned long *)&v50[8];
      v13 = v14;
      v60 = v47;
      v61 = v48;
      v17 = v49;
      v64 = v51;
      v65 = v52;
      v66 = v53;
      v67 = v54;
      v68 = v55;
      v69 = v56;
      v70 = v57;
      v71 = v58;
      v72 = v59;
      v73 = (*v6)[1];
      v74 = v45;
      v75 = v46;
      memcpy(&v16,&v4,0x10);
      *(unsigned __int128 *)v78 = *v1;
      v79 = v53;
      v80 = v54;
      v81 = v55;
      v82 = v56;
      v83 = v57;
      v84 = v58;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_8AliasKeyB23_EENtNtB8_9allocator12ArcAllocatorE4seekB2q_ECs8hsSsqM5tuH_9delta_app(&v10,v16,0);
      if (!v44) break;
      v22 = (unsigned long)v44 << 3;
      v24 = a1;
      v21 = v43;
      while( true ) {
        v26 = *v21;
        v25 = &v24[1];
        v19 = *v24;
        v20 = *(unsigned int *)(v26 + 0x1228);
        if (*(unsigned int *)(v26 + 0x10) & 1) break;
        if (v20 <= v19) goto label_100923c3c;
        v21 = (long *)(v26 + v19 * 8 + 0x1230);
        v22 -= 8;
        v24 = v25;
        if (!v22) goto label_100923bdc;
      }
      v112 = v68;
      v8 = v112;
      v112 = v66;
      if (v20 <= v19) { // branch-flip
label_100923aa4:
        v113 = (undefined7)((unsigned long)v66 >> 8);
        v115 = (undefined7)((unsigned long)v67 >> 8);
        v114 = (char)v67;
        v118 = (undefined3)((unsigned long)v68 >> 0x28);
        v117 = (unsigned long)v68 >> 8;
        v119 = v69;
        v120 = v70;
        v121 = v71;
        v122 = CONCAT26(v75,CONCAT42(v74,CONCAT11(v73,v72)));
        v9 = v13;
        v103 = v60;
        v104 = v61;
        v106 = (unsigned int)((unsigned long)v17 >> 0x20);
        v105 = SUB84(v17,0);
        *(unsigned long *)&v3[8] = v63;
        *(unsigned long *)v3 = (unsigned long)v62;
        *(unsigned long *)&v111[8] = v65;
        *(unsigned long *)v111 = v64;
        v110 = (undefined3)((unsigned long)v63 >> 0x28);
        v109 = (unsigned long)v63 >> 8;
        v108 = SUB168(*(unsigned __int128 *)v3,1);
        v107 = SUB81(v62,0);
        v116 = v8;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_8AliasKeyB23_EENtNtB8_9allocator12ArcAllocatorE11extend_withAB17_j1_ECs8hsSsqM5tuH_9delta_app(&v10,&v9,1);
      }
      else {
        v26 += v19 * 0x78;
        v85 = *(unsigned long **)(v26 + 0x1250);
        v33 = *(unsigned long *)(v26 + 0x1268);
        v87 = (undefined7)((unsigned long)*(unsigned long *)(v26 + 0x1258) >> 8);
        v86 = (char)*(unsigned long *)(v26 + 0x1258);
        v89 = (undefined7)((unsigned long)*(unsigned long *)(v26 + 0x1260) >> 8);
        v88 = (char)*(unsigned long *)(v26 + 0x1260);
        v92 = (undefined3)((unsigned long)v33 >> 0x28);
        v91 = (unsigned long)v33 >> 8;
        v90 = (char)v33;
        v93 = *(unsigned long *)(v26 + 0x1270);
        v102 = *(unsigned long *)(v26 + 0x1298);
        v94 = *(long *)(v26 + 0x1278);
        v96 = (undefined7)((unsigned long)*(unsigned long *)(v26 + 0x1280) >> 8);
        v95 = (char)*(unsigned long *)(v26 + 0x1280);
        v33 = *(unsigned long *)(v26 + 0x1290);
        v98 = (undefined7)((unsigned long)*(unsigned long *)(v26 + 0x1288) >> 8);
        v97 = (char)*(unsigned long *)(v26 + 0x1288);
        v101 = (undefined3)((unsigned long)v33 >> 0x28);
        v100 = (unsigned long)v33 >> 8;
        v99 = (char)v33;
        *(unsigned long *)&v4[8] = v65;
        *(unsigned long *)v4 = v64;
        v104 = v62;
        v106 = (unsigned int)((unsigned long)v63 >> 0x20);
        v105 = (unsigned int)v63;
        v110 = (undefined3)((unsigned long)v65 >> 0x28);
        v109 = (unsigned long)v65 >> 8;
        v108 = SUB168(*(unsigned __int128 *)v4,1);
        v107 = (char)v64;
        *(unsigned long *)&v111[8] = v67;
        *(unsigned long *)v111 = v66;
        v113 = (undefined7)((unsigned long)v68 >> 8);
        v118 = (undefined3)((unsigned long)v70 >> 0x28);
        v117 = (unsigned long)v70 >> 8;
        v116 = v70;
        v115 = (undefined7)((unsigned long)v69 >> 8);
        v114 = (char)v69;
        v119 = v71;
        if ((((char)v93 != v112) || (v85 != v62)) || (*(char *)&v105 = (char)v63, v18 = v86 != (char)v105, v18)) goto label_100923aa4;
        v5 = (undefined7)((unsigned long)v63 >> 8);
        if (v86) {
          if ((*(long *)(v26 + 0x1230) == v13) && (CONCAT17(v90,v89) == v108 && CONCAT17(v88,v87) == CONCAT17(v107,v5))) goto label_1009239cc;
          goto label_100923aa4;
        }
        if ((*(long *)(v26 + 0x1230) != v13) || ((CONCAT17(v88,v87) != CONCAT17(v107,v5) || CONCAT17(v90,v89) != v108) || v91 != v109)) goto label_100923aa4;
label_1009239cc:
        *(char *)&v119 = (char)v71;
        v18 = (char)v102 != (char)v119;
        if (((v18) || (v94 != v67)) || (v95 != v8)) goto label_100923aa4;
        if (!v95) {
          if ((CONCAT17(v97,v96) == CONCAT17(v114,v113) && CONCAT17(v99,v98) == CONCAT17(v116,v115)) && v100 == v117) goto label_100923a50;
          goto label_100923aa4;
        }
        if (CONCAT17(v99,v98) != CONCAT17(v116,v115) || CONCAT17(v97,v96) != CONCAT17(v114,v113)) goto label_100923aa4;
label_100923a50:
        if (*(unsigned long **)(v26 + 0x1238) != v60) goto label_100923aa4;
        if (v73 & 1) { // branch-flip
label_100923a60:
          v113 = (undefined7)((unsigned long)v66 >> 8);
          v112 = v66;
          v115 = (undefined7)((unsigned long)v67 >> 8);
          v114 = (char)v67;
          v118 = (undefined3)((unsigned long)v68 >> 0x28);
          v117 = (unsigned long)v68 >> 8;
          v116 = v68;
          v119 = v69;
          v120 = v70;
          v121 = v71;
          v122 = CONCAT26(v75,CONCAT42(v74,CONCAT11(v73,v72)));
          v9 = v13;
          v103 = v60;
          v104 = v61;
          v106 = (unsigned int)((unsigned long)v17 >> 0x20);
          v105 = SUB84(v17,0);
          *(unsigned long *)&v2[8] = v63;
          *(unsigned long *)v2 = (unsigned long)v62;
          *(unsigned long *)&v111[8] = v65;
          *(unsigned long *)v111 = v64;
          v110 = (undefined3)((unsigned long)v63 >> 0x28);
          v109 = (unsigned long)v63 >> 8;
          v108 = SUB168(*(unsigned __int128 *)v2,1);
          v107 = SUB81(v62,0);
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_8AliasKeyB23_EENtNtB8_9allocator12ArcAllocatorE11update_withNCINvMs6_B1a_INtB1a_13FragmentIndexB23_B3o_E14insert_aliasesINtNtNtNtB2v_4iter8adapters6cloned6ClonedINtNtNtB2v_5slice4iter4IterB17_EEEs1_0ECs8hsSsqM5tuH_9delta_app(&v10,1,&v9);
        }
        else {
          v112 = v8;
          if (v17) {
            v22 = __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1b_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB19_8AliasKeyB22_EENtNtB7_9allocator12ArcAllocatorE4itemCs8hsSsqM5tuH_9delta_app(&v10);
            if ((v22) && (!*(long *)(v22 + 0x18))) goto label_100923a60;
            if (v17) {
              v22 = *v17;
              *v17 = v22 + -1;
              LORelease();
              if (v22 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb14fragment_index13LiteralOriginE9drop_slowBK_(&v17);
              }
            }
          }
        }
      }
      if (v28 == v31) goto label_100923b98;
    }
label_100923bdc:
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778d3a2,0x28,0x10953b068);
label_100923bf4:
    if ((long *)0x15 <= v29) goto label_100923c48;
    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1r_5delta7DeltaIdENCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyINtB1p_8AliasKeyB2i_ENvMsx_B1p_B1m_3keyE0ECs8hsSsqM5tuH_9delta_app(v27,v29);
    v23 = a1;
    v32 = a0;
  }
}
