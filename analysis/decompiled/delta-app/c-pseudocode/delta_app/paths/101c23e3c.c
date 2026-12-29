// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::paths::read_current_user_marker
// Address: 0x101c23e3c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsf6Ugp14WWaS_9delta_app5paths24read_current_user_marker(unsigned long *a0,unsigned long a1,unsigned long a2) // return-dupe
{
  unsigned long *****v1; // stack - 0x98 | x23
  void *v2; // stack - 0x90 | x21
  long v3; // stack - 0xb0 | x1
  unsigned long *****v4; // stack - 0x98 | x23 | x8
  char v5; // stack - 0x80 | w8
  void *v6; // stack - 0x78 | x8
  unsigned long *****v7; // stack - 0x50 | stack - 0xa8 | x19 | x8
  unsigned long *****v8; // stack - 0x60 | stack - 0xa8 | x19
  unsigned long v9; // x0 | x23
  unsigned long v10; // x0
  unsigned long v11; // x24
  unsigned long *****v12; // stack - 0xa8 | x19
  void *v13; // stack - 0xa0 | x22
  void *v14; // stack - 0x90 | x21
  unsigned long v15; // stack - 0x88
  char v16; // stack - 0x7f | w24
  unsigned long v17; // stack - 0x70 | x8
  unsigned long v18; // stack - 0x68 | x9
  void *v19; // stack - 0x58 | stack - 0xa0 | x22
  void *v20; // stack - 0x48 | stack - 0xa0 | x22
  
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v3,a1,a2,"current-userremotesdelta-devdatabase path has no parentaccount database directory has no parentworktreesdelta-trunkDELTA_FIRST_RUNdirectory has no existing ancestordirectory has no namethe database directory argument is set once at startupmanaged-repositories",0xc);
  __RNvNvNtCs82bWklYMk3w_3std2fs14read_to_string5inner(&v4,v12,v13);
  v2 = v14;
  v1 = v4;
  if (v4 != (unsigned long *****)0xffffffffffffffff) { // branch-flip
    __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsf6Ugp14WWaS_9delta_app(v14,v15);
    __RNvXs5_Csa65VZgGohNJ_7user_idNtB5_6UserIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&v5);
    if (v5 != '\x01') { // branch-flip
      a0[2] = v17;
      a0[3] = v18;
      *a0 = 1;
      a0[1] = 0;
    }
    else {
      v7 = v12;
      v20 = v13;
      v4 = (unsigned long *****)&v7;
      v14 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10938a584,&v4);
      a0[2] = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCshzAZL2CbgnI_4ulid6base3211DecodeErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app((unsigned char)v16,&v5);
      *a0 = 2;
      a0[1] = 0;
    }
    if (v1)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
  }
  else {
    v11 = (unsigned long)v14 & 3;
    if (2 <= v11) { // branch-flip
      if (v11 != 2) // branch-flip
        v9 = (unsigned long)v14 >> 0x20;
      else {
        v9 = (unsigned long)v14 >> 0x20;
        v9 = (**(void **)(__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8))(v9);
      }
    }
    else if (v11) // branch-flip
      v9 = (unsigned char)v14[0x1f];
    else {
      v9 = (unsigned char)v14[0x10];
    }
    if (v9 & 0xff) { // branch-flip
      v8 = v12;
      v19 = v13;
      v7 = (unsigned long *****)&v8;
      v20 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10938a579,&v7);
      v10 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(v2,&v5);
      a0[1] = 0;
      a0[2] = v10;
      *a0 = 2;
    }
    else {
      *a0 = 0;
      a0[1] = 0;
      if (2 <= v11 - 2 && v11) {
        v6 = &v2[-1];
        v5 = '\x03';
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v6);
      }
    }
  }
  if (v3) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v3,1);
    return;
  }
  return;
}
