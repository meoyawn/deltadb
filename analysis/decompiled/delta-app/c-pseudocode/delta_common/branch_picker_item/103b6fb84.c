// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::branch_picker_item::branch_commit_subject_aside
// Address: 0x103b6fb84; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common18branch_picker_item27branch_commit_subject_aside(unsigned long *a0,void *a1,unsigned long a2)
{
  void *v1; // x0 | x21
  unsigned long *v2; // x0
  unsigned long *v3; // x8
  unsigned long v4; // x23
  
  if (0 <= (long)a2) goto label_103b6fbb0;
  v4 = 0;
  while( true ) {
    a1 = (void *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v4,a2);
    a0 = v3;
label_103b6fbb0:
    if (!a2) break;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = 1;
    v1 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
    if (v1) {
      memcpy(v1,a1,a2);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v2 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
label_103b6fc44:
      if (v2) {
        *v2 = 1;
        v2[1] = 1;
        v2[2] = a2;
        v2[3] = (unsigned long)v1;
        v2[4] = a2;
        *(char *)&a0[2] = 1;
        *a0 = (unsigned long)v2;
        a0[1] = 0x109768508;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  v1 = (void *)0x1;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
  goto label_103b6fc44;
}
