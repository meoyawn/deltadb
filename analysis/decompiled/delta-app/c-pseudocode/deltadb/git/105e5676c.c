// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::git::new_async_git_command
// Address: 0x105e5676c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs3D23YHuNlAj_7deltadb3git21new_async_git_command(unsigned long *a0)
{
  unsigned long v1; // d0 | d1 | ram 0x106fed4d0 | stack - 0x110
  unsigned long v2; // q0 | q1 | ram 0x106fed4d8 | stack - 0x108
  unsigned long v3; // stack - 0xb8
  unsigned short *v4; // q0 | stack - 0x118 | x0
  unsigned long v5; // d1 | stack - 0x100
  unsigned long v6; // d0 | q1 | ram 0x106fe71c0 | stack - 0xf8
  unsigned long v7; // d0 | q0 | ram 0x106fe71c8 | stack - 0xf0
  unsigned long v8; // q0 | stack - 0xe8
  unsigned long v9; // d0 | stack - 0xe0
  unsigned long v10; // q0 | stack - 0xd8
  unsigned long v11; // d1 | stack - 0xd0
  unsigned long v12; // q1 | stack - 0xc8
  unsigned int v13; // s0 | stack - 0xc0
  unsigned int v14; // stack - 0xbc
  unsigned long v15; // stack - 0xb0
  unsigned long v16; // stack - 0x90
  unsigned long v17; // stack - 0x58
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = (unsigned short *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(3,1);
  v1 = dat_106fed4d0;
  if (v4) {
    *(char *)&v4[1] = 0x74;
    *v4 = 0x6967;
    v2 = dat_106fed4d8;
    v5 = 8;
    v10 = 0;
    v12 = 0;
    v6 = dat_106fe71c0;
    v7 = dat_106fe71c8;
    v14 = CONCAT31(SUB43(v14,1),0xff);
    v13 = 0xffff0000;
    v3 = 1;
    v15 = 0;
    v16 = 0;
    v17 = 0;
    __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec11spec_extendINtB6_3VecNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringEINtB4_10SpecExtendBT_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB22_7flatten7FlattenINtNtB26_6option8IntoIterARej2_EENCINvMs_NtNtCsNn12BVW0uK_4util7command6darwinNtB3P_7Command4argsB2L_B3A_E0EE11spec_extendCs3D23YHuNlAj_7deltadb(&v2,&v3);
    a0[8] = v9;
    a0[9] = v10;
    a0[10] = v11;
    a0[0xb] = v12;
    a0[0xc] = CONCAT44(v14,v13);
    *a0 = 3;
    a0[1] = (unsigned long)v4;
    a0[2] = v1;
    a0[3] = v2;
    a0[4] = v5;
    a0[5] = v6;
    a0[6] = v7;
    a0[7] = v8;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,3); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
