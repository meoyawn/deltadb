// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x10064d6f0

void __RINvCs40CL2fjZNU_5delta18invalid_invocationReEB2_(void *a0,unsigned long a1)
{
  unsigned long v1 [2]; // stack - 0x70
  void *v2; // x0 | x21
  unsigned long v3; // stack - 0x50 | stack - 0x60 | x1 | x19
  void *v4; // stack - 0x58 | x0 | x21
  unsigned long v5; // stack - 0x50 | stack - 0x60 | x1 | x19
  unsigned long v6; // stack - 0x48
  unsigned long v7; // stack - 0x40
  unsigned short v8; // stack - 0x38
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a1,1);
  if (v2) {
    memcpy(v2,a0,a1);
    v6 = 0x10067ae81;
    v7 = 0x12;
    v4 = v2;
    v8 = 0xf00;
    v1[0] = 0;
    v3 = a1;
    v5 = a1;
    __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v1);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,a1); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}