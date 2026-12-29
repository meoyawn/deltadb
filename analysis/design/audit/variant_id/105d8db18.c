// Generated c pseudocode; not original source.
// Address: 0x105d8db18; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvCscrEF41KkH36_9versioned24read_recorded_variant_idRShECs3D23YHuNlAj_7deltadb(char *a0,unsigned long *a1,unsigned int *a2)
{
  unsigned int v1; // w19
  unsigned char v2; // w23 | w3
  unsigned char v3; // stack - 0x52 | w2 | w23 | w3 | w8
  unsigned char *v4; // stack - 0x50 | x8
  unsigned long v5; // x0
  unsigned char v6; // stack - 0x51 | w23 | w3
  void *v7; // stack - 0x48
  
  if (a1[1]) { // branch-flip
    v2 = *(unsigned char *)*a1;
    *a1 = (unsigned long)&((unsigned char *)*a1)[1];
    a1[1] = a1[1] + -1;
    v1 = *a2;
    if (v1 + 4UL != 0x12) { // branch-flip
      ((unsigned char *)a2)[v1 + 4UL] = v2;
      *a2 = v1 + 1;
    }
    else {
      __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x10993a508);
      ((unsigned char *)a2)[0x12] = v2;
      *a2 = v1 + 1;
    }
    if ('\0' <= (char)v2) {
      a0[1] = v2;
      *a0 = 0;
      return;
    }
    if (0x90 <= v2) { // branch-flip
      if (0xa0 <= v2) { // branch-flip
        if (0xc0 <= v2) { // branch-flip
          v3 = v2;
          if (0xe0 <= v2)
            v3 = 0xe0;
          v6 = v2;
          if ((v3 & 0xfc) == 0xcc) {
            __RINvCscrEF41KkH36_9versioned22read_recorded_unsignedRShECs3D23YHuNlAj_7deltadb(a0,a1,v3,v2,a2); // tail-call
            return;
          }
        }
        else {
          v3 = 0xa0;
          v6 = v2 & 0x1f;
        }
      }
      else {
        v3 = 0x90;
        v6 = v2 & 0xf;
      }
    }
    else {
      v3 = 0x80;
      v6 = v2 & 0xf;
    }
    v4 = &v3;
    v7 = __RNvXs4_NtCs4XOKGQdHBC6_3rmp6markerNtB5_6MarkerNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    v5 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093b96ea,&v4);
  }
  else {
    v5 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs3D23YHuNlAj_7deltadb(0x10993a900);
  }
  *(unsigned long *)&a0[8] = v5;
  *a0 = 1;
  return;
}
