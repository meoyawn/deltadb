// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::terminal::TerminalTool>::new
// Address: 0x1032471d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCsjRfj4QlNGuc_5tools8terminalNtB4_12TerminalTool3new()
{
  let mut v1: u64; // q0 | ram 0x109688ed0
  let mut v2: u64; // d1 | ram 0x109688ed8
  let mut v3: u64; // q1 | ram 0x109688ee0
  let mut v4: *mut struct_131; // x0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut struct_131;
  if v4 != core::ptr::null_mut__ {
    (*v4).field_0x10 = 0;
    (*v4).field_0x18 = 0;
    v3 = dat_109688ee0;
    v2 = dat_109688ed8;
    v1 = dat_109688ed0;
    (*v4).field_0x20 = dat_109688ec8;
    (*v4).field_0x28 = v1;
    (*v4).field_0x30 = v2;
    (*v4).field_0x38 = v3;
    (*v4).field_0x0 = 1;
    (*v4).field_0x8 = 1;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
