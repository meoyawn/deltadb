// Generated c pseudocode; not original source.
// Address: 0x1056710f4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(long *a0,unsigned long a1)
{
  long v1; // stack - 0x58 | x22
  long v2; // stack - 0x58 | x22 | x8
  long v3; // stack - 0x50 | x0 | x20
  unsigned int v4; // stack - 0x50 | stack - 0x58 | w1
  unsigned int v5; // stack - 0x4c | stack - 0x54 | w8
  long v6; // stack - 0x48 | stack - 0x50 | x21 | x9
  
  __RINvNtNtCs4XOKGQdHBC6_3rmp6decode3str23read_str_len_with_nreadRShECselsIFnXOfRf_12delta_remote(&v2);
  if (v2 != 1) { // branch-flip
    __RINvCscrEF41KkH36_9versioned19read_declared_bytesRShECselsIFnXOfRf_12delta_remote(&v2,a1,v4);
    v1 = v2;
    v3 = CONCAT44(v5,v4);
    if (v2 == -1) {
      *a0 = -1;
      a0[1] = v3;
      return;
    }
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&v2,v3,v6);
    if (v2 != 1) {
      *a0 = v1;
      a0[1] = v3;
      a0[2] = v6;
      return;
    }
    v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string13FromUtf8ErrorE4fromCselsIFnXOfRf_12delta_remote(&v2);
  }
  else {
    v5 = (unsigned int)((unsigned long)v6 >> 0x20);
    v4 = (unsigned int)v6;
    v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCselsIFnXOfRf_12delta_remote(&v2);
  }
  *a0 = -1;
  a0[1] = v3;
  return;
}
