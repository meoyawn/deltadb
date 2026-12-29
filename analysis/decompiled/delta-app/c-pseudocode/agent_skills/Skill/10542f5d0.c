// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_skills::Skill>::render
// Address: 0x10542f5d0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs2_CswNYa5su7Pa_12agent_skillsNtB5_5Skill6render(long *a0,void *a1)
{
  void *v1; // stack - 0x90 | x20 | x23 | x27
  void *v2; // stack - 0x78 | x22 | x25
  unsigned long ****v3; // stack - 0x70 | x24
  unsigned long ****v4; // stack - 0x80 | x1 | x22 | x8
  unsigned long ****v5; // stack - 0x98 | x1 | x24 | x8
  long v6; // d0 | stack - 0xc0 | x8
  unsigned long ****v7; // stack - 0xa8
  unsigned long **v8; // stack - 0xd0 | x9
  char v9; // stack - 0x61
  unsigned long v10; // stack - 0x88 | x21 | x25 | x26 | x8 | x9
  unsigned long ****v11; // stack - 0x70 | stack - 0x80 | x22 | x23
  long v12; // stack - 0xb0 | x22 | x24 | x26
  unsigned long ****v13; // stack - 0x70 | x22 | x23
  unsigned long ****v14; // stack - 0x98 | x24
  unsigned long v15; // stack - 0x88 | x26
  unsigned long v16; // x27
  void *v17; // stack - 0x78 | x0 | x19 | x28
  unsigned long v18; // stack - 0x90 | stack - 0xd8 | x21
  unsigned long v19; // stack - 0xc8 | x8
  long v20; // q0 | stack - 0xb8 | x8
  long v21; // stack - 0xb0 | x22 | x24 | x26 | x28 | x8
  void *v22; // stack - 0xa0
  void *v23; // stack - 0x90 | x20 | x21 | x23 | x27
  unsigned long v24; // stack - 0x88 | x21 | x25 | x26
  void *v25; // stack - 0x78 | x22 | x25 | x28
  unsigned long ****v26; // stack - 0x70 | x22 | x23 | x24
  
  v10 = ((unsigned long *)a1)[0x11] ^ 0x8000000000000000;
  if (0 <= (long)((unsigned long *)a1)[0x11])
    v10 = 2;
  if (v10) { // branch-flip
    if (v10 != 1) { // branch-flip
      v5 = NULL;
      v23 = (void *)0x1;
      v26 = (unsigned long ****)0x60000020;
      v4 = (unsigned long ****)&v5;
      v24 = 0;
      v25 = (void *)0x1098b9fb0;
      if (__RNvXs0_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeLabelNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt((long)a1 + 0xa0,&v4))
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10910b9c7,0x37,&v9,0x1098b9f00,0x1098b9fe0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v15 = v24;
      v18 = v23;
      v14 = v5;
      __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath7display(&v4,((unsigned long *)a1)[0x12],((unsigned long *)a1)[0x13],0);
      v11 = v26;
      if (0 <= (long)v26) goto label_10542f6c0;
      v16 = 0;
      do {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v16,v11);
label_10542f6c0:
        v2 = v25;
        if (!v11) {
          v17 = (void *)0x1;
          if ((long)v4 <= 0) goto label_10542f70c;
          goto label_10542f700;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v16 = 1;
        v17 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v11,1);
      } while (!v17);
      memcpy(v17,v2,(unsigned long)v11);
      if (1 <= (long)v4) {
label_10542f700:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v4,1);
      }
label_10542f70c:
      v8 = &dat_10910b9a9;
      v19 = 7;
      v13 = v11;
    }
    else {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v4,(long)a1 + 0x90);
      v14 = (unsigned long ****)0xffffffffffffffff;
      v8 = &dat_10910b9a3;
      v19 = 6;
      v11 = v4;
      v13 = v26;
      v17 = v25;
    }
  }
  else {
    v11 = (unsigned long ****)0xffffffffffffffff;
    v19 = 7;
    v14 = (unsigned long ****)0xffffffffffffffff;
    v8 = &dat_10910b99c;
  }
  __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&v4,((unsigned long *)a1)[6],((unsigned long *)a1)[7]);
  v23 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v5 = (unsigned long ****)&v4;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x10940edb4,&v5);
  if (v4)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4,1);
  if (v14 != (unsigned long ****)0xffffffffffffffff) { // branch-flip
    __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&v4,v18,v15);
    v22 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v7 = (unsigned long ****)&v4;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10940edd0,&v7);
    if (v4)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4,1);
    v10 = v24;
    v1 = v23;
    if (v24 <= (unsigned long)(v6 - v21)) { // branch-flip
      if (v24) goto label_10542f7d0;
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&v6,v21,v24,1,1);
label_10542f7d0:
      memcpy((void *)(v20 + v21),v1,v10);
    }
    v12 = v21 + v10;
    v21 = v12;
    if (v5)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v5,1);
    if (v14)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v14,1);
  }
  else {
    v12 = v21;
  }
  v5 = (unsigned long ***)&v8;
  v23 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCswNYa5su7Pa_12agent_skills;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10940edea,&v5);
  v3 = v26;
  v2 = v25;
  if (v26 <= (unsigned long ****)(v6 - v12)) { // branch-flip
    if (v26) goto label_10542f860;
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&v6,v12,v26,1,1);
    v12 = v21;
label_10542f860:
    memcpy((void *)(v20 + v12),v2,(unsigned long)v3);
  }
  v12 += (long)v3;
  v21 = v12;
  if (v4)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v4,1);
  if (v11 != (unsigned long ****)0xffffffffffffffff) {
    __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&v4,v17,v13);
    v22 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v7 = (unsigned long ****)&v4;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10940ee00,&v7);
    if (v4)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4,1);
    v10 = v24;
    v1 = v23;
    if (v24 <= (unsigned long)(v6 - v12)) { // branch-flip
      if (v24) goto label_10542f8f0;
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&v6,v12,v24,1,1);
      v12 = v21;
label_10542f8f0:
      memcpy((void *)(v20 + v12),v1,v10);
    }
    v21 = v12 + v10;
    if (v5)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v5,1);
    if (v11)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v11,1);
  }
  __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&v4,((unsigned long *)a1)[0xc],((unsigned long *)a1)[0xd]);
  v22 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v7 = (unsigned long ****)&v4;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10940ee20,&v7);
  if (v4)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4,1);
  v10 = v24;
  v1 = v23;
  if (v24 <= (unsigned long)(v6 - v21)) { // branch-flip
    v12 = v21;
    if (!v24) goto label_10542f9a0;
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&v6,v21,v24,1,1);
  }
  v12 = v21;
  memcpy((void *)(v20 + v21),v1,v10);
label_10542f9a0:
  v21 = v12 + v10;
  if (v5)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v5,1);
  *a0 = v6;
  a0[1] = v20;
  a0[2] = v21;
  return;
}
