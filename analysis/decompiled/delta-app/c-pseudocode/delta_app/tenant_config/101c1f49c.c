// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::tenant_config::parse_origin
// Address: 0x101c1f49c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config12parse_origin(long *a0,unsigned long a1,unsigned long a2,unsigned long a3,unsigned long a4) // return-dupe
{
  char v1 [16]; // stack - 0xc8 | x1:x0
  char *v2; // tmp
  void *v3; // stack - 0x90 | x21
  unsigned long v4; // stack - 0x100 | x1
  char *v5; // sp | stack - 0x98 | x20
  char *v6; // d0 | stack - 0xf0
  char *v7; // sp | stack - 0x40
  bool v8; // tmpzr | zr
  long v9; // x0
  unsigned long v10; // x3
  unsigned long v11; // stack - 0xf8 | x2
  int *v12; // q0 | stack - 0xe8
  unsigned long v13; // d0 | d1 | stack - 0x88 | stack - 0xe0 | x1
  long v14; // q0 | q1 | stack - 0x80 | stack - 0xd8
  char v15 [16]; // d0 | q0 | q1 | stack - 0x78 | stack - 0xd0 | w3
  char v16 [16]; // d1 | q1 | q2 | stack - 0x68 | stack - 0xc0
  char v17 [16]; // d0 | q0 | stack - 0x58 | stack - 0xb0
  long v18; // stack - 0x48 | stack - 0xa0 | x8
  void *v19; // stack - 0x90 | x21
  unsigned long v20; // d0 | stack - 0x88 | stack - 0xe0 | x1
  long v21; // q0 | stack - 0x80
  char v22 [16]; // q1 | stack - 0x78 | stack - 0xd0
  char v23 [16]; // q2 | stack - 0x68
  char v24 [16]; // q0 | stack - 0x58
  long v25; // stack - 0x48 | x8
  void *v26; // stack - 0x38
  
  *(unsigned long *)&v1[8] = 0;
  *(unsigned long *)v1 = *(unsigned long *)&v15[8];
  *(unsigned __int128 *)v15 = *(unsigned __int128 *)v1 << 0x40;
  v6 = NULL;
  v13 = 0;
  v4 = a1;
  v11 = a2;
  __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&v5,&v6,a3,a4);
  v2 = (char *)v5;
  if (v5 == (unsigned long *)0xffffffffffffffff) {
    v26 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
    v7 = &v4;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x10938a559,&v7);
    v9 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCs3N5aYKVk5GD_3url6parser10ParseErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app((unsigned long)v19 & 0xff,&v6);
    *a0 = -1;
    a0[1] = v9;
    return;
  }
  v3 = v19;
  v13 = v20;
  v14 = v21;
  memcpy(&v15,&v22,0x10);
  memcpy(&v16,&v23,0x10);
  memcpy(&v17,&v24,0x10);
  v18 = v25;
  v6 = (char *)v5;
  v12 = (int *)v19;
  *(unsigned int *)&v15[0xc] = SUB164(*(unsigned __int128 *)v22,0xc);
  v10 = (unsigned int)*(unsigned int *)&v15[0xc];
  v8 = *(unsigned int *)&v15[0xc] != 0; // branch-flip
  if (v8) {
    if (v20 <= v10) { // branch-flip
      if ((v20 != v10) || (!v19)) {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v19,v20,0,v10,0x1095e6fa0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
    }
    else if (((char *)v19)[v10] <= '\xbf')
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v19,v20,0,v10,0x1095e6fa0);
    v8 = *(unsigned int *)&v15[0xc] == 5;
    if (((v8) && (*(int *)v19 == 0x70747468 && ((char *)v19)[4] == 's')) && (__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8host_str(&v6))) {
      *(unsigned __int128 *)v1 = __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4path(&v6);
      if ((((SUB168(*(unsigned __int128 *)v1,8) == 1) && (*SUB168(*(unsigned __int128 *)v1,0) == '/')) && ((!__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url5query(&v6) && ((!__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8fragment(&v6) && (!SUB168(__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8username(&v6),8))))))) && (!__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8password(&v6))) {
        a0[4] = *(unsigned long *)v15;
        a0[5] = *(unsigned long *)&v15[8];
        a0[6] = *(unsigned long *)v16;
        a0[7] = *(unsigned long *)&v16[8];
        a0[8] = *(unsigned long *)v17;
        a0[9] = *(unsigned long *)&v17[8];
        a0[10] = v18;
        *a0 = (long)v6;
        a0[1] = (long)v12;
        a0[2] = v13;
        a0[3] = v14;
        return;
      }
    }
  }
  else if (!v19) {
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v19,v20,0,v10,0x1095e6fa0);
  }
  v19 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
  v5 = &v4;
  v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109381c04,&v5);
  *a0 = -1;
  a0[1] = v9;
  if (!v2)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
  return;
}
