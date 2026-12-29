// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x10064d8dc

unsigned long __RNCNvCs40CL2fjZNU_5delta18decode_credentials0B3_(long *a0)
{
  unsigned long v1; // stack - 0x60
  long v2 [2]; // stack - 0x58 | x8
  unsigned long v3; // x0 | x20
  unsigned long v4; // x9
  char *v5; // stack - 0x48 | x0
  unsigned long v6; // stack - 0x40
  unsigned long v7; // stack - 0x38
  unsigned long v8; // stack - 0x30
  unsigned short v9; // stack - 0x28
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x44,1);
  if (v5) {
    v5[0x40] = 'o';
    v5[0x41] = 'k';
    v5[0x42] = 'e';
    v5[0x43] = 'n';
    *(unsigned long *)v5 = *(unsigned long *)&s_10067ae99[0x4e];
    *(unsigned long *)&v5[8] = *(unsigned long *)&s_10067ae99[0x56];
    *(unsigned long *)&v5[0x10] = *(unsigned long *)&s_10067ae99[0x5e];
    *(unsigned long *)&v5[0x18] = *(unsigned long *)&s_10067ae99[0x66];
    *(char (*)[16])&v5[0x20] = *(unsigned __int128 *)&s_10067ae99[0x6e];
    *(char (*)[16])&v5[0x30] = *(unsigned __int128 *)&s_10067ae99[0x7e];
    v7 = 0x10067ae81;
    v8 = 0x12;
    v6 = 0x44;
    v9 = 0xf00;
    v2[1] = 0x44;
    v1 = 0;
    v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(&v1);
    if (*a0 != 1) { // branch-flip
      if ((!*a0) && (a0[2]))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[1],a0[2],1);
    }
    else {
      v4 = a0[1] & 3;
      if ((2 <= v4 - 2) && (v4)) {
        v2[0] = a0[1] - 1;
        v1 = CONCAT71(SUB87(v1,1),3);
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(v2);
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0,0x28,8);
    return v3;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x44); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}