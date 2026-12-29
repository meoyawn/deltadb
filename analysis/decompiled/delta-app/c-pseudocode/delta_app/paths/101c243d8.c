// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::paths::write_current_user_marker
// Address: 0x101c243d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCsf6Ugp14WWaS_9delta_app5paths25write_current_user_marker(unsigned long *a0,unsigned long a1,unsigned long a2,unsigned long a3)
{
  void *v1; // stack - 0x70 | x23
  unsigned long v2; // stack - 0xf0 | x2
  char *v3; // sp | stack - 0xb0 | x8
  long **v4; // stack - 0x74 | stack - 0x78 | x1 | x8
  long v5; // stack - 0xc8 | x1
  unsigned long *v6; // stack - 0x60 | stack - 0xe0 | x0 | x1 | x21
  long v7; // stack - 0x90 | x1
  unsigned long **v8; // stack - 0x50 | stack - 0xd8 | x19 | x8
  unsigned long *v9; // stack - 0x60 | stack - 0xe0 | x0 | x21
  long v10; // x0 | x19 | x20 | x23
  unsigned long v11; // x0 | x20
  unsigned long v12; // stack - 0xe8 | x3
  unsigned long **v13; // stack - 0xd8 | x19
  void *v14; // stack - 0xd0 | x22
  unsigned long v15; // stack - 0xc0 | x19
  unsigned long v16; // stack - 0xb8 | x3
  void *v17; // stack - 0xa8
  unsigned long ***v18; // stack - 0xa0 | x8
  void *v19; // stack - 0x98
  unsigned long v20; // stack - 0x88 | x24
  unsigned long v21; // stack - 0x80 | x3
  void *v22; // stack - 0x70 | x23
  unsigned long v23; // stack - 0x68 | x3
  unsigned long v24; // stack - 0x58 | stack - 0xd8 | x1 | x20
  void *v25; // stack - 0x48 | stack - 0xd0 | x22
  
  v3 = (char *)CONCAT53(SUB85(v3,3),0x101ff);
  v2 = a2;
  v12 = a3;
  v10 = __RNvMsD_NtCs82bWklYMk3w_3std2fsNtB5_10DirBuilder7__create(&v3,a0,a1);
  if (v10) { // branch-flip
    v4 = &v6;
    v22 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v6 = a0;
    v13 = (unsigned long **)a1;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x10938a59b,&v4);
    v11 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(v10,&v3);
  }
  else {
    v4 = (long **)CONCAT44(((unsigned int *)&v4)[1],__RNvNtCs82bWklYMk3w_3std7process2id());
    v3 = (unsigned long *)0x1095e7068;
    v17 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
    v18 = &v4;
    v19 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x109381cdb,&v3);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v6,a0,a1,v15,v16);
    if (v5)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v5,1);
    v17 = __RNvXs4_Csa65VZgGohNJ_7user_idNtB5_6UserIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v3 = &v2;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v7,0x10935a902,&v3);
    v10 = __RNvNvNtCs82bWklYMk3w_3std2fs5write5inner(v13,v14,v20,v21);
    if (v7)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v7,1);
    if (v10) { // branch-flip
      v8 = v13;
      v25 = v14;
      v4 = (long **)&v8;
      v22 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x10938a5cb,&v4);
      v11 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(v10,&v3);
    }
    else {
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v4,a0,a1,"current-userremotesdelta-devdatabase path has no parentaccount database directory has no parentworktreesdelta-trunkDELTA_FIRST_RUNdirectory has no existing ancestordirectory has no namethe database directory argument is set once at startupmanaged-repositories",0xc);
      v1 = v22;
      v10 = __RNvNtNtCs82bWklYMk3w_3std3sys2fs6rename(v13,v14,v22,v23);
      if (v10) { // branch-flip
        v8 = &v9;
        v25 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v9 = a0;
        v24 = a1;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x10938a5a7,&v8);
        v11 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(v10,&v3);
      }
      else {
        v11 = 0;
      }
      if (v4)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v4,1);
    }
    if (v6)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v6,1);
  }
  return v11;
}
