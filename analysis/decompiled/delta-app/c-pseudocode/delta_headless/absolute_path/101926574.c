// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::absolute_path
// Address: 0x101926574; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsltTK35yF6pL_14delta_headless13absolute_path(unsigned long *a0,char (*a1)[16]) // return-dupe x3
{
  void **v1; // stack - 0x70 | x23
  void *v2; // stack - 0x68 | x22
  char v3 [16]; // q0 | stack - 0xc0 | x1 | x20
  void **v4; // stack - 0x70 | x23 | x8
  void *v5; // stack - 0xa0
  char v6 [32]; // stack - 0x90
  void *v7; // x0 | x22
  unsigned long v8; // stack - 0xb0 | x0 | x21 | x8
  void *v9; // x20
  long v10; // stack - 0xc0 | x1 | x21
  unsigned long v11; // x23 | x24
  long v12; // stack - 0xb0 | x21 | x8
  unsigned long v13; // stack - 0x98 | stack - 0xb0 | x21 | x8
  void *v14; // stack - 0x68 | stack - 0x78 | x22 | x23
  unsigned long v15; // stack - 0x60
  
  v9 = ((void **)*a1)[1];
  v11 = *(unsigned long *)a1[1];
  if (__RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11is_absolute(v9,v11) & 1) { // branch-flip
    *(unsigned __int128 *)v3 = *a1;
    v12 = *(unsigned long *)a1[1];
  }
  else {
    __RNvNtCs82bWklYMk3w_3std3env11current_dir(&v4);
    v2 = v14;
    v1 = v4;
    if (v4 == (void **)0xffffffffffffffff) {
      v8 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECsltTK35yF6pL_14delta_headless(v14,0x107dbb185,0x25);
      *a0 = 0xffffffffffffffff;
      a0[1] = v8;
      v10 = *(long *)*a1;
      if (!v10)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v10,1); // return-dupe
      return;
    }
    v10 = *(long *)*a1;
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v3,v14,v15,v9,v11);
    if (v10)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v10,1);
    if (v1)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
  }
  v8 = v12;
  if (0 <= v12) goto label_10192662c;
  v11 = 0;
  do {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v11,v8);
label_10192662c:
    v9 = (void *)*(unsigned long *)&v3[8];
    if (!v8) {
      v7 = (void *)0x1;
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&v4,1,0);
      goto label_1019266c0;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = 1;
    v7 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,1);
  } while (!v7);
  memcpy(v7,v9,v8);
  __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&v4,v7,v8);
label_1019266c0:
  if (v4) { // branch-flip
    *a0 = v8;
    a0[1] = (unsigned long)v7;
    a0[2] = v8;
    v10 = *(unsigned long *)v3;
    if (!*(unsigned long *)v3)
      return;
  }
  else {
    if (v8)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v8,1);
    v5 = v9;
    v13 = v8;
    v4 = &v5;
    v14 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x1093799dd,&v4);
    v4 = (void **)0xffffffffffffffff;
    v8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECsltTK35yF6pL_14delta_headless(v6,&v4);
    *a0 = 0xffffffffffffffff;
    a0[1] = v8;
    v10 = *(unsigned long *)v3;
    if (!*(unsigned long *)v3)
      return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v10,1);
  return;
}
