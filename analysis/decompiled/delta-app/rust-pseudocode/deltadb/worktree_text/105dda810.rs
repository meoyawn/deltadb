// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::worktree_text::InvalidFragmentLineage>::new
// Address: 0x105dda810; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsi_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB5_22InvalidFragmentLineage3new(mut a0: *mut struct_140, mut a1: *mut u64, mut a2: u8)
{
  let mut v1: *mut struct_139; // x0
  let mut v2: u64; // q0
  let mut v3: u64; // d1
  let mut v4: u64; // q1
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut struct_139;
  if v1 != core::ptr::null_mut__ {
    (*v1).field_0x0 = 0;
    (*v1).field_0x10 = 0;
    (*v1).field_0x28 = 0;
    (*v1).field_0x58 = 0;
    (*v1).field_0x60 = 8;
    (*v1).field_0x68 = 0;
    (*v1).field_0x78 = 2;
    (*v1).field_0xc0 = 2;
    (*v1).field_0xf0 = 2;
    (*v1).field_0xf8 = 0;
    (*v1).field_0x100 = 0;
    (*v1).field_0x108 = 0;
    v2 = a1[1];
    v3 = a1[2];
    v4 = a1[3];
    (*a0).field_0x0 = *a1;
    (*a0).field_0x8 = v2;
    (*a0).field_0x10 = v3;
    (*a0).field_0x18 = v4;
    (*a0).field_0x28 = a2;
    (*a0).field_0x20 = v1 as *mut u64;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
