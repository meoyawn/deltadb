// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::terminal::TerminalTool>::new
// Address: 0x1032471d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCsjRfj4QlNGuc_5tools8terminalNtB4_12TerminalTool3new(void)
{
  unsigned long v1; // q0 | ram 0x109688ed0
  unsigned long v2; // d1 | ram 0x109688ed8
  unsigned long v3; // q1 | ram 0x109688ee0
  struct_131 *v4; // x0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = (struct_131 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8);
  if (v4) {
    v4->field_0x10 = 0;
    v4->field_0x18 = 0;
    v3 = dat_109688ee0;
    v2 = dat_109688ed8;
    v1 = dat_109688ed0;
    v4->field_0x20 = dat_109688ec8;
    v4->field_0x28 = v1;
    v4->field_0x30 = v2;
    v4->field_0x38 = v3;
    v4->field_0x0 = 1;
    v4->field_0x8 = 1;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
