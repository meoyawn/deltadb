// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: acp_client::connection::completion_details
// Address: 0x1035e7cac; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCslNuI3ivjBNK_10acp_client10connection18completion_details(unsigned long *a0,long *a1)
{
  unsigned long v1; // d0 | stack - 0x58
  unsigned long *v2; // stack - 0x40 | x8
  char v3; // stack - 0x21
  char *v4; // x0
  unsigned long v5; // q0 | stack - 0x50
  unsigned long v6; // stack - 0x48 | x8
  unsigned long v7; // stack - 0x38
  unsigned long v8; // stack - 0x30
  
  if (*a1 != -1) { // branch-flip
    v1 = 0;
    v5 = 1;
    v8 = 0x60000020;
    v2 = &v1;
    v6 = 0;
    v7 = 0x1096ef9a8;
    if (!__RNvXs4_NtCslNuI3ivjBNK_10acp_client10connectionNtB5_15ConnectionErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1,&v2)) {
      *a0 = v1;
      a0[1] = v5;
      a0[2] = v6;
      return;
    }
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyErrorcannot poll Select twicecannot clone `Sender` -- too many outstanding sendersdescription() is deprecated; use Display",0x37,&v3,0x1096ef808,0x1096ef9d8);
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x13,1);
    if (v4) {
      v4[0xf] = 's';
      v4[0x10] = 'h';
      v4[0x11] = 'e';
      v4[0x12] = 'd';
      *(unsigned long *)v4 = *(unsigned long *)&s_107eb31d7[0x17f];
      *(unsigned long *)&v4[8] = *(unsigned long *)&s_107eb31d7[0x187];
      *a0 = 0x13;
      a0[1] = (unsigned long)v4;
      a0[2] = 0x13;
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x13); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
