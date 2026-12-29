// Generated c pseudocode; not original source.
// Address: 0x105d45824; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RINvXs6b_NtCs3D23YHuNlAj_7deltadb7historyNtB7_14CreateMapDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(unsigned long a0)
{
  char v1; // stack - 0x40 | w8
  char v2; // stack - 0x30 | stack - 0x40 | w8
  long v3; // x0
  int v4; // stack - 0x3c | w20 | w9
  unsigned short v5; // stack - 0x3f | w9
  char v6; // stack - 0x3d | w9
  int v7; // stack - 0x3c | w20 | w9
  unsigned long v8; // stack - 0x38 | x10
  unsigned short v9; // stack - 0x2f | stack - 0x3f | w9
  char v10; // stack - 0x2d | stack - 0x3d | w9
  int v11; // stack - 0x2c | stack - 0x3c | w20 | w9
  unsigned long v12; // stack - 0x28 | stack - 0x38 | x10
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v1);
  if (v1 != '\xff') {
    v9 = v5;
    v10 = v6;
    v2 = v1;
    v11 = v7;
    v12 = v8;
    return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v2);
  }
  v4 = v7;
  if (v7) {
    do {
      v3 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a0);
      if (v3)
        return v3;
      v4 -= 1;
    } while (v4);
    return 0;
  }
  return 0;
}
