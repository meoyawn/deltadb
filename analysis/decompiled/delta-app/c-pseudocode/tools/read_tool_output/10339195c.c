// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::read_tool_output
// Address: 0x10339195c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsjRfj4QlNGuc_5tools16read_tool_output(long *a0,long a1,long a2,unsigned long a3) // return-dupe x3
{
  char *v1; // x8
  unsigned long *v2; // x21 | x8
  void *v3; // stack - 0xa8 | x23
  long *v4; // d0 | stack - 0x98 | x19 | x8
  char v5 [48]; // stack - 0x138
  long v6; // stack - 0x148 | x1
  long v7; // stack - 0x108 | x8
  long v8; // stack - 0x158 | stack - 0xf0 | x8
  long v9; // stack - 0xc8 | x1 | x9
  long *v10; // stack - 0xd8 | x11 | x8
  long v11; // stack - 0xb0 | x22
  long v12; // stack - 0xb0 | tmp_ldxn | x22 | x8
  unsigned long v13; // stack - 0xa0 | x19 | x24
  unsigned long *v14; // x21
  long v15; // stack - 0xf8 | x25
  unsigned long v16; // x27
  long v17; // tmp_ldxn | x0 | x28 | x8
  unsigned long v18; // stack - 0x140 | x2
  long v19; // stack - 0x100 | x8
  long v20; // stack - 0xf8 | x1 | x25 | x8
  long v21; // stack - 0xe8 | x20
  long v22; // stack - 0xe0 | x19
  unsigned long v23; // stack - 0xd0 | x10
  char v24 [16]; // q0 | stack - 0xc0
  void *v25; // stack - 0xa8 | x23
  unsigned long v26; // stack - 0xa0 | x24
  void *v27; // q0 | stack - 0x90
  char *v28; // stack - 0x88 | x19 | x8
  void *v29; // stack - 0x80
  long **v30; // stack - 0x78 | x8
  void *v31; // stack - 0x70
  
  v6 = a2;
  v18 = a3;
  __RNvMs1_NtCsd3o7nXBhynO_6thread6blocksNtB7_6Thread16tool_output_text(&v4);
  if (v4 != (long *)0xffffffffffffffff) {
    *a0 = (long)v4;
    a0[1] = (long)v27;
    a0[2] = (long)v28;
    return;
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v5,a1);
  v4 = &v6;
  v27 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
  v29 = __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v28 = v5;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v7,0x1093ab5b5,&v4);
  v4 = (long *)0x5;
  __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCshxvaOLs88l5_5alloc3vec3VecTINtNtB1B_4sync3ArceENtNtB1B_6string6StringEENCNvCsjRfj4QlNGuc_5tools19recent_tool_outputs0EB2Q_(&v8,a1 + 0x10,&v4);
  if (!v22) {
    v17 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsjRfj4QlNGuc_5tools9ToolErrorE4fromB1l_(__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECsjRfj4QlNGuc_5tools(&v7),6);
    *a0 = -1;
    a0[1] = v17;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTINtNtB7_4sync3ArceENtNtB7_6string6StringEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsjRfj4QlNGuc_5tools(&v8);
    if (!v8)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v8 * 0x28,8);
    return;
  }
  if ((unsigned long)(v7 - v20) < 0x5f)
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&v7,v20,0x5f,1,1);
  v17 = 0;
  v1 = (char *)(v19 + v20);
  *(unsigned long *)&v1[0x20] = *(unsigned long *)&s_107e8f1a4[0x20];
  *(unsigned long *)&v1[0x28] = *(unsigned long *)&s_107e8f1a4[0x28];
  *(unsigned long *)&v1[0x30] = *(unsigned long *)&s_107e8f1a4[0x30];
  *(unsigned long *)&v1[0x38] = *(unsigned long *)&s_107e8f1a4[0x38];
  *(unsigned long *)&v1[0x40] = *(unsigned long *)&s_107e8f1a4[0x40];
  *(unsigned long *)&v1[0x48] = CONCAT17(s_107e8f1a4[0x4f],s_107e8f1a4._72_7_);
  *(unsigned long *)&v1[0x4f] = CONCAT71(s_107e8f1a4._80_7_,s_107e8f1a4[0x4f]);
  *(unsigned long *)&v1[0x57] = *(unsigned long *)&s_107e8f1a4[0x57];
  *(unsigned long *)v1 = *(unsigned long *)s_107e8f1a4;
  *(unsigned long *)&v1[8] = *(unsigned long *)&s_107e8f1a4[8];
  *(unsigned long *)&v1[0x10] = *(unsigned long *)&s_107e8f1a4[0x10];
  *(unsigned long *)&v1[0x18] = *(unsigned long *)&s_107e8f1a4[0x18];
  v20 += 0x5f;
  v16 = v22 * 0x28;
  do {
    v2 = (unsigned long *)(v21 + v17);
    if (v2[2] == -1) {
      if (v16 + -0x28 != v17) {
        v13 = (unsigned long)((v16 - v17) - 0x28U) / 0x28;
        do {
          v14 = &v2[5];
          v17 = *(long *)*v14;
          *(long *)*v14 = v17 + -1;
          LORelease();
          if (v17 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v14);
          }
          if (v2[7])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2[8],v2[7],1);
          v13 -= 1;
          v2 = v14;
        } while (v13);
      }
      break;
    }
    v10 = (long *)*v2;
    v23 = v2[1];
    *(unsigned __int128 *)v24 = *(char (*)[16])&v2[3];
    v27 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v28 = v5;
    v30 = &v10;
    v29 = __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v31 = __RNvXsV_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceENtNtCs8Mbv00yxnRz_4core3fmt7Display3fmtCsjRfj4QlNGuc_5tools;
    v9 = v2[2];
    v4 = &v9;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v11,0x1093ab5e9,&v4);
    v13 = v26;
    v3 = v25;
    v12 = v11;
    if (v26 <= (unsigned long)(v7 - v20)) { // branch-flip
      v15 = v20;
      if (v26) goto label_103391b34;
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&v7,v20,v26,1,1);
label_103391b34:
      v15 = v20;
      memcpy((void *)(v19 + v20),v3,v13);
    }
    v20 = v15 + v13;
    if (v12)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v12,1);
    if (v9)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v24,v9,1);
    v12 = *v10;
    *v10 = v12 + -1;
    LORelease();
    if (v12 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v10);
    }
    v17 += 0x28;
  } while (v16 - v17);
  if (v8)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v8 * 0x28,8);
  v17 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsjRfj4QlNGuc_5tools9ToolErrorE4fromB1l_(__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECsjRfj4QlNGuc_5tools(&v7),6);
  *a0 = -1;
  a0[1] = v17;
  return;
}
