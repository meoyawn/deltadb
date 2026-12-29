// Generated c pseudocode; not original source.
// Address: 0x105cdaa04; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvNtCs3D23YHuNlAj_7deltadb8worktree21worktree_entry_deltas(unsigned long *a0,long *a1,long *a2)
{
  unsigned short *v1; // tmp
  long *v2; // x25 | x8
  unsigned int v3; // w8 | w9
  bool v4; // tmp
  unsigned long v5; // stack - 0x108 | stack - 0x170 | stack - 0x198 | stack - 0xe8 | x11 | x8
  long v6; // x3
  unsigned int v7; // stack - 0x95 | stack - 0x98 | w8
  unsigned short v8; // tmp
  char v9; // stack - 0x11f | w20 | w8
  unsigned char v10; // stack - 0x178 | w10 | w8
  char v11 [16]; // q0 | stack - 0x110 | stack - 0x111 | stack - 0x118 | stack - 0x119 | stack - 0x11d | stack - 0x11e | stack - 0x11f | stack - 0x120 | x1:x0
  unsigned long v12; // stack - 0x178 | x19 | x22 | x8
  char v13 [16]; // q0 | stack - 0x101 | stack - 0x108 | stack - 0x109 | stack - 0x110
  char v14 [16]; // q0 | stack - 0x100 | stack - 0x90 | stack - 0xb0 | x8
  char v15; // stack - 0x11e | w21
  long v16; // stack - 0x150 | x25
  unsigned char v17; // stack - 0x120 | tmpzr | w8 | zr
  char v18 [17]; // stack - 0x71
  unsigned long v19; // stack - 0x138 | x8
  long *v20; // d0 | stack - 0x168 | x8
  undefined7 v21; // stack - 0x118
  long *v22; // stack - 0x130 | stack - 0xd0 | x20
  long v23; // tmp_ldxn | x22 | x8 | x9
  char *v24; // stack - 0x1b0 | x0 | x23 | x8
  unsigned long *v25; // stack - 0x148 | x0 | x12 | x22 | x26
  unsigned long v26; // stack - 0x170 | tmp_ldxn | x10 | x22 | x24 | x27 | x8
  long *v27; // stack - 0x110 | stack - 0x190 | stack - 0xf0 | x10 | x23 | x25 | x8
  char *v28; // stack - 0x140 | stack - 0x188 | stack - 0x1b0 | x0 | x23 | x8
  char (*v29)[16]; // x10
  unsigned long *v30; // stack - 0x148 | x0 | x12 | x22 | x26
  unsigned long v31; // q1 | stack - 0x109 | x13
  unsigned long v32; // stack - 0x100 | stack - 0x108 | stack - 0x120 | stack - 0xe8 | x19 | x27 | x28
  long v33; // stack - 0x180 | stack - 0x1a0 | stack - 0xe0 | tmp_ldxn | x19 | x20 | x21 | x22 | x8
  long *v34; // stack - 0x110 | stack - 0x190 | stack - 0xf0 | x10 | x21 | x23 | x24 | x25 | x26 | x8
  long *v35; // stack - 0x110 | stack - 0x158 | stack - 0xf0 | x19 | x21 | x22 | x25 | x26 | x8
  long *v36; // stack - 0x110 | stack - 0x158 | stack - 0x190 | stack - 0xf0 | x10 | x22 | x23
  long *v37; // stack - 0x110 | stack - 0xf0 | x21 | x22 | x26
  unsigned long v38; // stack - 0x120 | stack - 0x128 | x19 | x22 | x26
  long *v39; // stack - 0x110 | stack - 0x130 | stack - 0x158 | stack - 0xc8 | stack - 0xf0 | x20 | x21 | x22 | x24 | x26
  unsigned long v40; // stack - 0x108 | stack - 0xe8 | x27 | x28
  long v41; // stack - 0x150 | tmp_ldxn | x22 | x23 | x24 | x25 | x28 | x8
  unsigned long v42; // d1 | q0 | stack - 0x111
  long *v43; // stack - 0x1c8 | x0 | x23
  long v44; // stack - 0x1c0 | x1 | x24
  char *v45; // stack - 0x1b0 | x0 | x23
  long v46; // stack - 0x180 | x8
  unsigned long v47; // stack - 0x108 | stack - 0x170 | stack - 0x198 | stack - 0xe8 | x11 | x8 | x9
  long v48; // q0 | stack - 0x160 | x10 | x8
  long *v49; // stack - 0x158 | x19 | x22 | x24 | x8
  unsigned long *v50; // stack - 0x148 | x0
  char *v51; // stack - 0x140 | x23
  long *v52; // stack - 0x130 | x20
  unsigned long v53; // stack - 0x128 | x22
  char v54; // stack - 0x11f | w20
  char v55; // stack - 0x11e | w21
  unsigned int v56; // stack - 0x11d
  char v57; // stack - 0x119
  char v58; // stack - 0x111
  undefined7 v59; // stack - 0x110
  char v60; // stack - 0x109
  undefined7 v61; // stack - 0x108
  char v62; // stack - 0x101
  unsigned long v63; // stack - 0x100 | stack - 0x120 | x0 | x19 | x8 | x9
  unsigned long v64; // stack - 0xf8
  long *v65; // stack - 0x110 | stack - 0x190 | stack - 0xf0 | x10 | x21 | x23
  unsigned long v66; // stack - 0x108 | stack - 0x170 | stack - 0x198 | stack - 0xe8 | x11 | x27 | x8
  long v67; // stack - 0x180 | stack - 0x1a0 | stack - 0xe0 | x8
  long *v68; // stack - 0xc8 | stack - 0xd8 | x0 | x1 | x20 | x24
  long *v69; // stack - 0x130 | stack - 0xc8 | x20
  unsigned long v70; // stack - 0x138 | stack - 0xc0 | x8
  long *v71; // stack - 0xb8 | x9
  unsigned int v72; // stack - 0x98 | w8
  undefined3 v73; // stack - 0x94
  char v74 [16]; // q0 | stack - 0x90 | stack - 0xb0
  
  v20 = NULL;
  v48 = 8;
  v49 = NULL;
  v34 = (long *)*a1;
  v40 = a1[1];
  v46 = a1[2];
  v17 = v34 != NULL;
  v33 = v46;
  if (!(bool)v17)
    v33 = 0;
  v32 = (unsigned long)v17;
  v57 = 0;
  v56 = 0;
  v55 = 0;
  v54 = 0;
  v58 = 0;
  v21 = 0;
  v60 = (char)((unsigned long)v34 >> 0x38);
  v59 = SUB87(v34,0);
  v62 = (char)(v40 >> 0x38);
  v61 = (undefined7)v40;
  v64 = 0;
  v63 = v32;
  v65 = v34;
  v66 = v40;
  v67 = v33;
  v68 = a2;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb9file_tree9EntryPathEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtNtB6_11collections5btree3map4IterINtNtB6_4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathENtNtB15_8worktree13WorktreeEntryENCNvB4U_21worktree_entry_deltas0EE9from_iterB15_(&v16,&v17);
  v57 = (char)((unsigned long)v18 >> 0x38);
  v56 = (unsigned int)((unsigned long)v18 >> 0x18);
  v55 = (unsigned long)v18 >> 0x10;
  v54 = (unsigned long)v18 >> 8;
  v17 = (unsigned char)v18;
  v25 = v50;
  v28 = v51;
  if ((char *)0x2 <= v51) goto label_105cdb284;
  v39 = v49;
  v41 = v16;
  if ((char *)((long)v20 - (long)v49) < v51) goto label_105cdb2b8;
label_105cdaaa0:
  v36 = v39;
  if (!v28) goto label_105cdab10;
  while( true ) {
    v26 = (long)v28 * 0x18;
    v39 = (long *)((long)v36 + (unsigned long)(v26 - 0x18U) / 0x18 + 1);
    v29 = (char (*)[16])(v48 + (long)v36 * 0x38 + 1);
    v30 = v25;
    do {
      v42 = v30[1];
      v21 = (undefined7)((unsigned long)*v30 >> 8);
      v57 = (char)*v30;
      v59 = (undefined7)((unsigned long)v42 >> 8);
      v58 = (char)v42;
      v31 = v30[2];
      v30 = &v30[3];
      v61 = (undefined7)((unsigned long)v31 >> 8);
      v60 = (char)v31;
      v29[-1][0xf] = 7;
      v11[1] = v54;
      v11[0] = v17;
      v11[2] = v55;
      *(unsigned int *)&v11[3] = v56;
      v11[7] = v57;
      memcpy(&v11[8],&v21,7);
      v11[0xf] = v58;
      *(unsigned long *)&(*v29)[0xf] = v42;
      *(unsigned long *)&v29[1][7] = v31;
      *v29 = *(unsigned __int128 *)v11;
      v26 -= 0x18;
      v29 = (char (*)[16])&v29[3][8];
    } while (v26);
label_105cdab10:
    if (v41)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v41 * 0x18,8);
    v36 = (long *)*a2;
    v5 = a2[1];
    v67 = a2[2];
    v17 = v36 != NULL;
    if (!(bool)v17)
      v67 = 0;
    v63 = (unsigned long)v17;
    v57 = 0;
    v56 = 0;
    v55 = 0;
    v54 = 0;
    v58 = 0;
    v21 = 0;
    v60 = (char)((unsigned long)v36 >> 0x38);
    v59 = SUB87(v36,0);
    v62 = (char)(v5 >> 0x38);
    v61 = (undefined7)v5;
    v64 = 0;
    v49 = v39;
    v65 = v36;
    v66 = v5;
    v68 = a1;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecTINtNtB6_4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathENtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeEntryEEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtNtB6_11collections5btree3map4IterB12_B1Y_ENCNvB20_21worktree_entry_deltass1_0EE9from_iterB22_(&v19,&v17);
    v38 = v53;
    v39 = v52;
    v57 = (char)((unsigned long)v18 >> 0x38);
    v56 = (unsigned int)((unsigned long)v18 >> 0x18);
    v55 = (unsigned long)v18 >> 0x10;
    v54 = (unsigned long)v18 >> 8;
    v17 = (unsigned char)v18;
    if (2 <= v53) {
      if (0x15 <= v53) // branch-flip
        __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathENtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeEntryENCINvMNtB15_5sliceSBZ_7sort_byNCNvB2f_21worktree_entry_deltass2_0E0INtNtB15_3vec3VecBZ_EEB2h_(v52,v53,&v17);
      else {
        __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathENtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeEntryENCINvMNtB1s_5sliceSB1m_7sort_byNCNvB2C_21worktree_entry_deltass2_0E0EB2E_(v52,v53,1,&v17);
      }
    }
    v41 = v38 * 0x40;
    v71 = &v39[v38 * 8];
    v22 = v39;
    v69 = v39;
    v70 = v19;
    if (!v38) {
label_105cdaf60:
      __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTINtNtB9_4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathENtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeEntryEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1X_(&v22);
      if (!v33) goto label_105cdb230;
      v39 = NULL;
      goto label_105cdafb4;
    }
label_105cdab9c:
    a1 = &v39[8];
    v9 = *(char *)&v39[2];
    v69 = a1;
    if (v9 == '\xff') goto label_105cdaf60;
    v35 = (long *)*v39;
    v26 = v39[1];
    if (!v9) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v24 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8);
      if (!v24) goto label_105cdb26c;
      *v24 = 4;
      v23 = 1;
      *(long **)&v24[8] = v35;
      *(long *)&v24[0x10] = v26;
      v39 = v49;
      a2 = v49;
      if (v20 == v49) {
label_105cdaef4:
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v20,v39,v23,8,0x38);
        a2 = v49;
      }
      goto label_105cdacc0;
    }
    v38 = v39[3];
    a2 = (long *)v39[4];
    if (v9 != '\x01') {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v24 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8);
      if (!v24) goto label_105cdb26c;
      *v24 = 5;
      *(long **)&v24[8] = v35;
      *(long *)&v24[0x10] = v26;
      v23 = 1;
      *(unsigned long *)&v24[0x18] = v38;
      *(long **)&v24[0x20] = a2;
      v39 = v49;
      a2 = v49;
      if (v20 == v49) goto label_105cdaef4;
      goto label_105cdacc0;
    }
    v10 = ((unsigned char *)v39)[0x11];
    v57 = (char)(v38 >> 0x38);
    v56 = (unsigned int)(v38 >> 0x18);
    v55 = v38 >> 0x10;
    v54 = v38 >> 8;
    v17 = v38;
    v58 = (char)((unsigned long)a2 >> 0x38);
    v21 = SUB87(a2,0);
    *(unsigned __int128 *)v11 = *(char (*)[16])&v39[5];
    v63 = v39[7];
    v62 = SUB161(*(unsigned __int128 *)v11,0xf);
    v61 = SUB167(*(unsigned __int128 *)v11,8);
    v60 = SUB161(*(unsigned __int128 *)v11,7);
    v59 = SUB167(*(unsigned __int128 *)v11,0);
    v3 = (unsigned int)v38 & 0xff;
    v12 = SUB168(*(unsigned __int128 *)v11,0);
    if (v3 != 1 && v38 & 0xff) {
      if (v3 != 2) goto label_105cdad6c;
      v23 = *v35;
      *v35 = v23 + 1;
      if (v23 <= -1) {
        (*(void *)SoftwareBreakpoint(1,0x105cdb324))(); // jump-as-call, return-dupe
        return;
      }
      v38 &= 0xff;
      v7 = *(unsigned int *)((long)(unsigned int *)((unsigned long)&v17 | 1) + 3);
      v73 = (undefined3)((unsigned int)v7 >> 8);
      v72._0_3_ = (undefined3)*(unsigned int *)((unsigned long)&v17 | 1);
      ((char *)&v72)[3] = (char)v7;
      *(unsigned long *)&v14[8] = v63;
      *(unsigned long *)v14 = SUB168(*(unsigned __int128 *)v11,8);
      v4 = 1;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v24 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
      v7 = v72;
label_105cdad64:
      v72 = v7;
      if (!v24) goto label_105cdb278;
      *v24 = v38;
      *(unsigned int *)&v24[1] = v7;
      ((char *)&v72)[3] = (char)((unsigned int)v7 >> 0x18);
      *(unsigned int *)&v24[4] = CONCAT31(v73,((char *)&v72)[3]);
      *(long **)&v24[8] = a2;
      *(unsigned long *)&v24[0x10] = v12;
      *(char (*)[16])&v24[0x18] = *(unsigned __int128 *)v14;
      *(long **)&v24[0x28] = v35;
      *(long *)&v24[0x30] = v26;
      v24[0x38] = 9;
      *(long **)&v24[0x40] = v35;
      *(long *)&v24[0x48] = v26;
      if (v17 == 1)
        v4 = 1;
      v24[0x50] = v10 & 1;
      if (!v4) {
        if (2 <= v17) { // branch-flip
          if (v17 != 2) goto label_105cdaf38;
        }
        else if (v17) // branch-flip
          (**(void **)(CONCAT17(v58,v21) + 0x20))(v63,CONCAT17(v60,v59),CONCAT17(v62,v61));
        else {
label_105cdaf38:
          v26 = *(long *)CONCAT17(v58,v21);
          *(long *)CONCAT17(v58,v21) = v26 + -1;
          LORelease();
          if (v26 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v21);
          }
        }
      }
      v23 = 2;
      v39 = v49;
      a2 = v49;
      if ((unsigned long)((long)v20 - (long)v49) <= 1) goto label_105cdaef4;
label_105cdacc0:
      memcpy((void *)(v48 + (long)a2 * 0x38),v24,v23 * 0x38);
      v49 = (long *)((long)a2 + v23);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v23 * 0x38,8);
      v41 -= 0x40;
      v28 = v24;
      v39 = a1;
      if (!v41) goto label_105cdaf60;
      goto label_105cdab9c;
    }
    if (v38 & 0xff) {
      *(unsigned __int128 *)v74 = *(char (*)[16])&v39[6];
      v23 = *v35;
      *v35 = v23 + 1;
      if (v23 <= -1) {
        (*(void *)SoftwareBreakpoint(1,0x105cdb324))();
        return;
      }
      v4 = 0;
      v38 = 1;
      memcpy(&v14,&v74,0x10);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v24 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
      v7 = v72;
      goto label_105cdad64;
    }
label_105cdad6c:
    v23 = *v35;
    *v35 = v23 + 1;
    if (v23 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x105cdb324))();
      return;
    }
    if (0 <= (long)v12) {
      if (v12) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v28 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1);
        if (!v28)
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v12); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        memcpy(v28,&a2[2],v12);
        v45 = v28;
        *(unsigned __int128 *)v11 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v12);
        v44 = SUB168(*(unsigned __int128 *)v11,8);
        v43 = SUB168(*(unsigned __int128 *)v11,0);
        v24 = v28;
      }
      else {
        v28 = (char *)0x1;
        v45 = (char *)0x1;
        *(unsigned __int128 *)v11 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,0);
        v44 = SUB168(*(unsigned __int128 *)v11,8);
        v43 = SUB168(*(unsigned __int128 *)v11,0);
        v24 = v45;
      }
      a2 = v43;
      if (v44) {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        a2 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v44,v43);
        v45 = v24;
      }
      if (!a2) goto label_105cdb30c;
      *a2 = 1;
      a2[1] = 1;
      memcpy(&a2[2],v28,v12);
      if (v12) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v12,1);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v24 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v24 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
      }
      v4 = 0;
      v7 = v72;
      goto label_105cdad64;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v45);
label_105cdb26c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
label_105cdb278:
    v25 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
label_105cdb284:
    if (0x15 <= v28) { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb9file_tree9EntryPathNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyINtNtB8_3cmp7ReversejENCNvNtB13_8worktree21worktree_entry_deltass_0E0INtNtB1R_3vec3VecBZ_EEB13_(v25,v28,&v17);
      v24 = (char *)((long)v20 - (long)v49);
      v39 = v49;
      v41 = v16;
    }
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb9file_tree9EntryPathNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyINtNtBa_3cmp7ReversejENCNvNtB1q_8worktree21worktree_entry_deltass_0E0EB1q_(v25,v28,1,&v17);
      v24 = (char *)((long)v20 - (long)v49);
      v39 = v49;
      v41 = v16;
    }
    v49 = v39;
    v16 = v41;
    if (v28 <= v24) goto label_105cdaaa0;
label_105cdb2b8:
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v20,v39,v28,8,0x38);
    v36 = v49;
  }
label_105cdafb4:
  if ((int)v32) {
    v35 = v34; // branch-flip
    if (v39) {
      v35 = v39;
      v37 = v39;
      if (((unsigned short *)v39)[0x165] <= v40) {
label_105cdaff8:
        v37 = (long *)v35[0x58];
        if (v37) goto label_105cdb000;
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930d18);
label_105cdb30c:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v43,v44);
        goto label_105cdb314;
      }
    }
    else {
      while (v40) {
        v40 -= 1;
        v35 = (long *)v35[0x5a];
      }
      v34 = NULL;
      v40 = 0;
      v37 = v35;
      if (!((short *)v35)[0x165]) goto label_105cdaff8;
    }
    v32 = v40;
label_105cdb018:
    if (v34) { // branch-flip
      v35 = &v37[v32 + 0x5b];
      do {
        v39 = (long *)*v35;
        v35 = &v39[0x5a];
        v34 = (long *)((long)v34 + -1);
      } while (v34);
      v40 = 0;
    }
    else {
      v40 = v32 + 1;
      v39 = v37;
    }
    v34 = &v37[v32 * 2];
    if (v36) {
      v41 = *v34;
      v33 = v34[1];
      v34 = v36;
      v47 = v5;
      while( true ) {
        v8 = ((unsigned short *)v34)[0x165];
        v35 = &v34[0x10];
        v26 = (unsigned long)v8 << 4;
        v38 = 0xffffffffffffffff;
        v27 = v34;
        do {
          v12 = v8;
          if (!v26) goto label_105cdb0c0;
          v2 = &v27[2];
          v23 = *v27;
          v6 = v27[1];
          v35 = &v35[6];
          v38 += 1;
          v26 -= 0x10;
          v3 = __RNvXs1_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_7RelPathNtNtCs8Mbv00yxnRz_4core3cmp10PartialOrd11partial_cmp(v41 + 0x10,v33,v23 + 0x10,v6) & 0xff;
          v27 = v2;
        } while (v3 == 1);
        v12 = v38;
        if (!v3) goto label_105cdb0f8;
label_105cdb0c0:
        if (!v47) goto label_105cdb0f4;
        v34 = (long *)v34[v12 + 0x5a];
        v47 -= 1;
      }
    }
    v35 = NULL;
    goto label_105cdb100;
  }
  goto label_105cdb314;
label_105cdb000:
  v34 = (long *)((long)v34 + 1);
  v1 = (unsigned short *)&v35[0x59];
  v32 = *v1;
  v35 = v37;
  if (*v1 < ((unsigned short *)v37)[0x165]) goto label_105cdb018;
  goto label_105cdaff8;
label_105cdb0f4:
  v35 = NULL;
label_105cdb0f8:
  v34 = &v37[v32 * 2];
label_105cdb100:
  __RNvNtCs3D23YHuNlAj_7deltadb8worktree21worktree_entry_action(&v17,&v37[v32 * 6 + 0x16],v35);
  if (v17 == 2) {
    v15 = v55;
    v9 = v54;
    v35 = v49;
    v33 = CONCAT17(v58,v21);
    if (v33) {
      v41 = *(long *)*v34;
      *(long *)*v34 = v41 + 1;
      if (v41 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x105cdb324))();
        return;
      }
      v41 = *v34;
      v26 = v34[1];
      if (v49 == v20)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v20);
      v28 = (char *)(v48 + (long)v35 * 0x38);
      *v28 = 8;
      *(long *)&v28[8] = v41;
      *(long *)&v28[0x10] = v26;
      *(long *)&v28[0x18] = v33;
      v13[7] = v60;
      memcpy(&v13,&v59,7);
      memcpy(&v13[8],&v61,7);
      v13[0xf] = v62;
      *(char (*)[16])&v28[0x20] = *(unsigned __int128 *)v13;
      *(unsigned long *)&v28[0x30] = v63;
      v49 = (long *)((long)v35 + 1);
    }
    v35 = v49;
    if (v15 != '\x02') {
      v33 = *(long *)*v34;
      *(long *)*v34 = v33 + 1;
      if (v33 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x105cdb324))();
        return;
      }
      v33 = *v34;
      v41 = v34[1];
      if (v49 == v20)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v20);
      v28 = (char *)(v48 + (long)v35 * 0x38);
      *v28 = 10;
      *(long *)&v28[8] = v33;
      *(long *)&v28[0x10] = v41;
      v28[0x18] = v15;
      v49 = (long *)((long)v35 + 1);
    }
    v35 = v49;
    if (v9 != '\x02') {
      v33 = *(long *)*v34;
      *(long *)*v34 = v33 + 1;
      if (v33 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x105cdb324))();
        return;
      }
      v33 = *v34;
      v41 = v34[1];
      if (v49 == v20)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v20);
      v28 = (char *)(v48 + (long)v35 * 0x38);
      *v28 = 9;
      *(long *)&v28[8] = v33;
      *(long *)&v28[0x10] = v41;
      v28[0x18] = v9;
      v49 = (long *)((long)v35 + 1);
    }
  }
  v34 = NULL;
  v32 = 1;
  v46 -= 1;
  if (!v46) {
label_105cdb230:
    *a0 = (unsigned long)v20;
    a0[1] = v48;
    a0[2] = (unsigned long)v49;
    return;
  }
  goto label_105cdafb4;
label_105cdb314:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e80);
  (*(void *)SoftwareBreakpoint(1,0x105cdb324))();
  return;
}
