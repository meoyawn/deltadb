// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::allowlist::AgentDefinition>::from_registry
// Address: 0x10369d618; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCslNuI3ivjBNK_10acp_client9allowlistNtB2_15AgentDefinition13from_registry(char (*a0)[16],struct_143 *a1) // return-dupe x2
{
  char v1 [16]; // q0 | stack - 0x80 | stack - 0xc8 | x8
  char v2 [16]; // q0 | stack - 0xa0
  void *v3; // stack - 0xc0 | x21
  void *v4; // stack - 0x50 | x22
  char v5 [32]; // stack - 0xf0
  long v6; // d1 | stack - 0xc8 | x8
  long v7; // d0 | q1 | stack - 0x58 | stack - 0x68 | x1
  unsigned long v8; // d2 | stack - 0x98
  void *v9; // x0
  long v10; // x1 | x20
  unsigned long v11; // x2
  unsigned long *v12; // x21
  void *v13; // stack - 0xa8 | stack - 0xd0 | x8
  void *v14; // d0 | q1 | stack - 0xc0 | x21
  long *v15; // d0 | q0 | stack - 0xb8 | x22
  void *v16; // q0 | stack - 0xb0
  void *v17; // stack - 0x50 | stack - 0xa8 | x8
  unsigned long v18; // stack - 0x48 | stack - 0xa0 | x8
  unsigned long v19; // q2 | stack - 0x90
  unsigned long v20; // stack - 0x88 | x8
  char v21 [16]; // d0 | d1 | q1 | stack - 0x58 | stack - 0x68 | stack - 0x70
  void *v22; // q0 | stack - 0x50 | stack - 0x60 | stack - 0xa8 | x8 | x9
  void *v23; // q0 | stack - 0x50 | stack - 0x60 | x22 | x9
  unsigned long v24; // stack - 0x48 | x8
  
  if ((a1->field_0x10 != 10) || (*a1->field_0x8 != 0x612d656475616c63 || *(short *)&a1->field_0x8[1] != 0x7063)) {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v6,a1);
    *(void **)&a0[1][8] = v14;
    *(long **)a0[2] = v15;
    *(long *)a0[1] = v6;
    *a0 = dat_107eb7a80;
  }
  else {
    __RNvMCsc1a2TbFOje5_6semverNtB2_7Version5parse(&v6,a1->field_0x38,a1->field_0x40);
    if (v6) { // branch-flip
      *(unsigned long *)&v1[8] = (unsigned long)v14;
      *(unsigned long *)v1 = v6;
      *(unsigned long *)&v21[8] = (unsigned long)v16;
      *(unsigned long *)v21 = (unsigned long)v15;
      v22 = v17;
      v13 = v17;
      if (a1->field_0xf0 != -1) { // branch-flip
        v6 = 0x1096f5710;
        v14 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCslNuI3ivjBNK_10acp_client;
        v16 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v15 = &a1->field_0x30;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v7,0x1093b19e5,&v6);
        v11 = a1->field_0x100;
        if ((v11 == v24) && (v4 = v23, v9 = (void *)a1->field_0xf8, !memcmp(v9,v23,v11))) {
          memcpy(a0,a1,0x138);
          a0[0x14] = *(unsigned __int128 *)v1;
          a0[0x15] = *(unsigned __int128 *)v21;
          *(void **)a0[0x16] = v22;
          *(unsigned long *)&a0[0x13][8] = 0x1096f5700;
          if (!v7)
            return;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v7,1);
          return;
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v6,a1);
        v17 = v23;
        v16 = (void *)v7;
        v18 = v24;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v8,&a1->field_0xf0);
        *(long **)&a0[1][8] = v15;
        *(void **)a0[2] = v16;
        *(unsigned long *)&v2[8] = v18;
        *(unsigned long *)v2 = (unsigned long)v17;
        *(char (*)[16])&a0[2][8] = *(unsigned __int128 *)v2;
        *(unsigned long *)&a0[3][8] = v8;
        *(unsigned long *)a0[4] = v19;
        *(unsigned long *)&a0[4][8] = v20;
        *(long *)&(*a0)[8] = v6;
        *(void **)a0[1] = v14;
        *(unsigned long *)*a0 = 0xffffffffffffffff;
      }
      else {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v6,a1);
        *(void **)&a0[1][8] = v14;
        *(long **)a0[2] = v15;
        *(long *)a0[1] = v6;
        *a0 = dat_107eb7a90;
      }
      __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v5);
      __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop((unsigned long)v5 | 8);
    }
    else {
      v3 = v14;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1,a1);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v7,&a1->field_0x30);
      v22 = v23;
      *(unsigned long *)&v21[8] = v7;
      a0[1] = *(unsigned __int128 *)v1;
      *(unsigned long *)a0[2] = *(unsigned long *)v21;
      *(long *)&a0[2][8] = v7;
      *(void **)a0[3] = v23;
      *(unsigned long *)&a0[3][8] = v24;
      *(void **)a0[4] = v3;
      *(unsigned long *)*a0 = dat_106fe7080;
      *(unsigned long *)&(*a0)[8] = dat_106fe7088;
    }
  }
  if (a1->field_0x0)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x8,a1->field_0x0,1);
  if (a1->field_0x18)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x20,a1->field_0x18,1);
  if (a1->field_0x30)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x38,a1->field_0x30,1);
  if (a1->field_0x48)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x50,a1->field_0x48,1);
  v10 = a1->field_0x78;
  if ((v10 != -1) && (v10))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x80,v10,1);
  v10 = a1->field_0x90;
  if ((v10 != -1) && (v10))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x98,v10,1);
  v10 = a1->field_0x70;
  if (v10) {
    v12 = (unsigned long *)(a1->field_0x68 + 8);
    do {
      if (v12[-1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v12,v12[-1],1);
      v12 = &v12[3];
      v10 -= 1;
    } while (v10);
  }
  if (a1->field_0x60)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x68,a1->field_0x60 * 0x18,8);
  v10 = a1->field_0xa8;
  if (v10 != -1 && v10)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0xb0,v10,1);
  v10 = a1->field_0xc0;
  if ((v10 != -1) && (v10))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0xc8,v10,1);
  v10 = a1->field_0xd8;
  if ((v10 != -1) && (v10))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0xe0,v10,1);
  v10 = a1->field_0xf0;
  if (v10 == -1)
    return;
  if (v10)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0xf8,v10,1);
  v10 = a1->field_0x118;
  if (v10) {
    v12 = (unsigned long *)(a1->field_0x110 + 8);
    do {
      if (v12[-1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v12,v12[-1],1);
      v12 = &v12[3];
      v10 -= 1;
    } while (v10);
  }
  if (a1->field_0x108)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x110,a1->field_0x108 * 0x18,8);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringB14_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&a1[1]);
  return;
}
