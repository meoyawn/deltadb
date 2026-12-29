// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::symlink_target::SymlinkTarget>::to_symlink_target_buf
// Address: 0x106284f20; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs3D23YHuNlAj_7deltadb14symlink_targetNtB2_13SymlinkTarget21to_symlink_target_buf(unsigned long *a0,void *a1,unsigned long a2)
{
  void *v1; // x0 | x20
  unsigned long *v2; // x8
  unsigned long v3; // x22
  
  if (0 <= (long)a2) goto label_106284f4c;
  v3 = 0;
  while( true ) {
    a1 = (void *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2);
    a0 = v2;
label_106284f4c:
    if (!a2) break;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = 1;
    v1 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
    if (v1) {
      memcpy(v1,a1,a2);
label_106284f8c:
      *a0 = a2;
      a0[1] = (unsigned long)v1;
      a0[2] = a2;
      return;
    }
  }
  v1 = (void *)0x1;
  goto label_106284f8c;
}
