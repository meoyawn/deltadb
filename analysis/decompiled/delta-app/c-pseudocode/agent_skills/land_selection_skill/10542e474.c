// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::land_selection_skill
// Address: 0x10542e474; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCswNYa5su7Pa_12agent_skills20land_selection_skill(long *a0,unsigned long *a1)
{
  long *v1; // stack - 0x200 | stack - 0x208 | x23 | x27 | x8
  void *v2; // stack - 0x100 | x24
  unsigned long v3; // stack - 0xd0 | x23
  char v4 [16]; // d0 | stack - 0x1e8 | stack - 0x2c0 | x8
  long v5; // d0 | stack - 0x1e8 | stack - 0x2c0 | x8
  unsigned long ****v6; // stack - 0xc0 | x1 | x8
  unsigned long ***v7; // stack - 0xd8 | x1
  unsigned long ****v8; // stack - 0xf0 | x1 | x8
  char v9 [8]; // q1 | q2 | stack - 0x150 | x0 | x1
  unsigned long ***v10; // stack - 0x110 | x8
  long v11; // stack - 0x108 | x23
  char v12 [16]; // q0 | stack - 0x108 | stack - 0x130 | stack - 0xd0 | x1
  char v13 [16]; // q0 | q3 | stack - 0x140 | x8
  long v14; // q1 | stack - 0x190 | stack - 0x268 | x8
  long *v15; // stack - 0x200 | stack - 0x208 | x8
  char (*v16)[16]; // stack - 0x128 | x0
  long v17; // stack - 0x108 | stack - 0x1e8 | x23 | x8
  unsigned long v18; // stack - 0xf8 | x25 | x8 | x9
  long *v19; // stack - 0x1f0 | stack - 0x200 | x23 | x27 | x28 | x8
  long v20; // stack - 0x258 | x26
  long *v21; // stack - 0x1f0 | x23 | x28
  long v22; // d0 | q0 | stack - 0x1e0 | stack - 0x2b8
  long v23; // d1 | q0 | stack - 0x1d8 | stack - 0x2b0
  long v24; // d1 | q1 | stack - 0x1d0 | stack - 0x2a8
  long v25; // d0 | q1 | stack - 0x1c8 | stack - 0x2a0
  long v26; // q0 | stack - 0x1c0 | stack - 0x298
  long v27; // d1 | stack - 0x1b8 | stack - 0x290
  long v28; // q1 | stack - 0x1b0 | stack - 0x288
  long v29; // d0 | stack - 0x1a8 | stack - 0x280
  long v30; // q0 | stack - 0x1a0 | stack - 0x278
  long v31; // d1 | stack - 0x198 | stack - 0x270
  long v32; // d0 | stack - 0x188 | stack - 0x260 | x8
  long v33; // q0 | stack - 0x180 | stack - 0x258 | x26 | x8
  long v34; // d1 | stack - 0x178 | stack - 0x250
  long v35; // q1 | stack - 0x170 | stack - 0x248
  long v36; // d0 | stack - 0x168 | stack - 0x240
  long v37; // q0 | stack - 0x160 | stack - 0x238
  long v38; // d1 | stack - 0x158 | stack - 0x230
  long v39; // q1 | stack - 0x228
  long v40; // d0 | stack - 0x220
  long v41; // q0 | stack - 0x140 | stack - 0x218
  long v42; // stack - 0x138 | stack - 0x210 | x8
  long *v43; // stack - 0x1f0 | stack - 0x200 | stack - 0x208 | x23 | x27 | x28 | x8
  unsigned long v44; // stack - 0x1f8 | x9
  long *v45; // stack - 0x1f0 | x23 | x28
  long v46; // d0 | q0 | stack - 0x1e0 | stack - 0x2b8
  long v47; // d1 | q0 | stack - 0x1d8 | stack - 0x2b0
  long v48; // d1 | q1 | stack - 0x1d0 | stack - 0x2a8
  long v49; // q1 | stack - 0x1c8
  long v50; // d2 | stack - 0x1c0
  long v51; // d1 | q2 | stack - 0x1b8 | x0
  long v52; // d0 | q1 | stack - 0x1b0 | x1
  long v53; // d0 | q0 | stack - 0x1a8
  long v54; // d1 | q0 | stack - 0x1a0 | x0
  long v55; // d1 | q1 | stack - 0x198 | x1
  long v56; // d2 | q1 | stack - 0x190
  long v57; // d0 | q2 | stack - 0x188
  long v58; // d3 | q0 | stack - 0x180
  long v59; // d1 | q3 | stack - 0x178
  char v60 [16]; // d0 | q0 | q1 | stack - 0x170
  char v61 [16]; // d1 | q0 | q1 | stack - 0x160 | x0 | x8
  unsigned long **v62; // d0 | stack - 0x148 | x1
  unsigned long v63; // stack - 0x120 | stack - 0xc8 | stack - 0xf8 | x8
  void *v64; // stack - 0x100 | x24
  unsigned long v65; // stack - 0xf8 | x25 | x8
  void *v66; // stack - 0xe8
  unsigned long v67; // stack - 0xd0 | x23
  unsigned long v68; // stack - 0xc8 | x1 | x8
  void *v69; // stack - 0xb8
  unsigned long ****v70; // stack - 0xb0 | x8
  void *v71; // stack - 0xa8
  char *v72; // stack - 0xa0 | x8
  void *v73; // stack - 0x98
  char *v74; // stack - 0x90 | x8
  void *v75; // stack - 0x88
  char *v76; // stack - 0x80 | x8
  void *v77; // stack - 0x78
  
  v4 = -0x8000000000000000;
  __RNvCswNYa5su7Pa_12agent_skills11parse_skill(&v5,0x10910b07a,0x8d0,&v4);
  if (v5 == 2) {
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10910b94a,0x31,&v4,0x1098b9ee0,0x1098b9e98);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x18); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v36 = *(unsigned long *)&v60[8];
  v37 = *(unsigned long *)v61;
  v38 = *(unsigned long *)&v61[8];
  v39 = (long)*(unsigned long *)v9;
  v40 = (long)v62;
  v41 = *(unsigned long *)v13;
  v42 = *(unsigned long *)&v13[8];
  v29 = v53;
  v30 = v54;
  v31 = v55;
  v14 = v56;
  v32 = v57;
  v33 = v58;
  v34 = v59;
  v35 = *(unsigned long *)v60;
  v4 = v5;
  v22 = v46;
  v23 = v47;
  v24 = v48;
  v25 = v49;
  v26 = v50;
  v27 = v51;
  v28 = v52;
  v44 = *a1;
  v1 = (long *)a1[1];
  v21 = &v1[a1[2] * 0x17];
  v15 = v1;
  v43 = v1;
  v45 = v21;
  if (a1[2]) {
    do {
      v19 = &v1[0x17];
      v17 = *v1;
      if (v17 == 2) goto label_10542e80c;
      v46 = v1[1];
      v47 = v1[2];
      v48 = v1[3];
      v49 = v1[4];
      v50 = v1[5];
      v51 = v1[6];
      v52 = v1[7];
      v53 = v1[8];
      v54 = v1[9];
      v55 = v1[10];
      v56 = v1[0xb];
      v57 = v1[0xc];
      v58 = v1[0xd];
      v59 = v1[0xe];
      *(unsigned __int128 *)v60 = *(char (*)[16])&v1[0xf];
      *(unsigned __int128 *)v61 = *(char (*)[16])&v1[0x11];
      *(unsigned __int128 *)v9 = *(char (*)[16])&v1[0x13];
      *(unsigned __int128 *)v13 = *(char (*)[16])&v1[0x15];
      v18 = *(unsigned long *)v61 ^ 0x8000000000000000;
      if (0 <= (long)*(unsigned long *)v61)
        v18 = 2;
      v5 = v17; // branch-flip
      if (v18) {
        if (v18 != 1) { // branch-flip
          v10 = (unsigned long ***)&v9[8];
          __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath7display(&v7,*(unsigned long *)&v61[8],*(unsigned long *)v9,0);
          v3 = v67;
          __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&v8,v67,v68);
          v6 = &v10;
          v70 = (unsigned long ****)&v8;
          v69 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtB6_7Display3fmtCswNYa5su7Pa_12agent_skills;
          v71 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v11,0x10940ecb7,&v6);
          if (v8)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v8,1);
          if (1 <= (long)v7)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v7,1);
          *(unsigned long *)&v12[8] = (unsigned long)v64;
          *(unsigned long *)v12 = v11;
          v63 = v65;
        }
        else {
          __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&v6,*(unsigned long *)v9,v62);
          v8 = (unsigned long ****)&v6;
          v66 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v7,0x10940ec80,&v8);
          if (v6)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v6,1);
          *(unsigned long *)&v12[8] = v67;
          *(unsigned long *)v12 = (unsigned long)v7;
          v63 = v68;
        }
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v16 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,1);
        if (!v16) {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x18);
        }
        *v16 = dat_10910b97b;
        *(unsigned long *)v16[1] = dat_10910b98b;
        v63 = 0x18;
        *(unsigned long *)&v12[8] = (unsigned long)v16;
        *(unsigned long *)v12 = 0x18;
      }
      __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&v8,v51,v52);
      __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&v7,v54,v55);
      v6 = (unsigned long ****)&v8;
      v69 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v70 = &v7;
      v71 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v72 = v12;
      v73 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v74 = &v13[8];
      v75 = __RNvXsg_NtCs8Mbv00yxnRz_4core3fmtbNtB5_7Display3fmt;
      v76 = &v13[9];
      v77 = __RNvXsg_NtCs8Mbv00yxnRz_4core3fmtbNtB5_7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v11,0x10940ed07,&v6);
      if (v7)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v7,1);
      if (v8)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v8,1);
      v18 = v65;
      v2 = v64;
      v17 = v11;
      if (v65 <= (unsigned long)(v14 - v33)) { // branch-flip
        v20 = v33;
        if (v65) goto label_10542e79c;
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&v14,v33,v65,1,1);
label_10542e79c:
        v20 = v33;
        memcpy((void *)(v32 + v33),v2,v18);
      }
      v33 = v20 + v18;
      if (v17)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v17,1);
      if (*(unsigned long *)v12)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v12[8],*(unsigned long *)v12,1);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&v5);
      v1 = v19;
    } while (v19 != v21);
    v19 = v21;
label_10542e80c:
    v43 = v19;
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCswNYa5su7Pa_12agent_skills5SkillENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&v15);
  a0[0x10] = v36;
  a0[0x11] = v37;
  a0[0x12] = v38;
  a0[0x13] = v39;
  a0[0x14] = v40;
  a0[0x15] = v41;
  a0[0x16] = v42;
  a0[8] = v29;
  a0[9] = v30;
  a0[10] = v31;
  a0[0xb] = v14;
  a0[0xc] = v32;
  a0[0xd] = v33;
  a0[0xe] = v34;
  a0[0xf] = v35;
  *a0 = v4;
  a0[1] = v22;
  a0[2] = v23;
  a0[3] = v24;
  a0[4] = v25;
  a0[5] = v26;
  a0[6] = v27;
  a0[7] = v28;
  return;
}
