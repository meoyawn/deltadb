// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::symlink_target::SymlinkTarget>::from_os_path
// Address: 0x106284de0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs3D23YHuNlAj_7deltadb14symlink_targetNtB2_13SymlinkTarget12from_os_path(unsigned long *a0,char *a1,unsigned long a2)
{
  char **v1; // stack - 0x68 | x8
  char *v2; // stack - 0x50
  char *v3; // stack - 0x78 | x0
  void *v4; // x0 | x22
  unsigned long v5; // stack - 0x58 | x0 | x20 | x9
  char *v6; // x8
  void *v7; // stack - 0x60 | x21 | x8
  unsigned long v8; // x0 | x23
  unsigned long v9; // stack - 0x70 | x1
  void *v10; // stack - 0x60 | x21 | x8
  unsigned long v11; // stack - 0x58 | x20 | x9
  unsigned long v12; // stack - 0x48 | stack - 0x58 | x20 | x9
  
  v3 = a1;
  v9 = a2;
  __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&v1);
  if (v1 == (char **)0x1) {
    v1 = &v3;
    v10 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs82bWklYMk3w_3std4path4PathNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
    v8 = 0x10943c7d2;
label_106284edc:
    v5 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v8,&v1);
    *a0 = 0xffffffffffffffff;
    a0[1] = v5;
    return;
  }
  v2 = (char *)v10;
  v12 = v11;
  if (0x10 <= v11) { // branch-flip
    if (__RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x5c,v10,v11) == 1) {
label_106284ec4:
      v1 = &v2;
      v10 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
      v8 = 0x10943c7f8;
      goto label_106284edc;
    }
  }
  else {
    if (!v11) {
      v4 = (void *)0x1;
      goto label_106284ea4;
    }
    v7 = v10;
    v5 = v11;
    do {
      v6 = (char *)&v7[1];
      if (*v7 == 0x5c) goto label_106284ec4;
      v5 -= 1;
      v7 = (void *)v6;
    } while (v5);
  }
  if (0 <= (long)v11) goto label_106284e74;
  v8 = 0;
  do {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v8,v11);
label_106284e74:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = 1;
    v4 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v11,1);
  } while (!v4);
  memcpy(v4,v10,v11);
label_106284ea4:
  *a0 = v11;
  a0[1] = (unsigned long)v4;
  a0[2] = v11;
  return;
}
