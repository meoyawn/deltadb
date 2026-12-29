// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::thread_clipboard::item
// Address: 0x1038c73d0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common16thread_clipboard4item(unsigned long *a0,unsigned long a1,unsigned long *a2)
{
  unsigned long v1; // d1 | q1 | stack - 0x38 | stack - 0x68
  unsigned long *v2; // x0
  unsigned long v3; // d1 | stack - 0x40 | x8
  unsigned long v4; // d0
  unsigned long v5; // q0
  unsigned long v6; // d0 | q1 | stack - 0x30 | stack - 0x60
  unsigned long v7; // q0 | stack - 0x28 | stack - 0x58 | x8
  
  __RNvNtCs5yj3heXl1W2_12delta_common16thread_clipboard8metadata(&v1,a1,a2[1],a2[2]);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8);
  if (v2) {
    v3 = a2[2];
    v4 = *a2;
    v5 = a2[1];
    *v2 = 0;
    v2[1] = v4;
    v2[2] = v5;
    v2[5] = v6;
    v2[6] = v7;
    v2[3] = v3;
    v2[4] = v1;
    *a0 = 1;
    a0[1] = (unsigned long)v2;
    a0[2] = 1;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
