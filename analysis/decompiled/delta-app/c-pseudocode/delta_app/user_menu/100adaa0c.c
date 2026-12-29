// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::user_menu::plan_chip
// Address: 0x100adaa0c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app9user_menu9plan_chip(struct_45 *a0,unsigned char a1,unsigned long a2)
{
  char v1 [16]; // d0 | q0 | stack - 0x40
  unsigned long v2; // x0
  unsigned long v3; // x1
  long v4; // x9
  
  v4 = *(long *)__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a2);
  if (3 <= a1) { // branch-flip
    if (a1 != 3) { // branch-flip
      if (a1 != 4) { // branch-flip
        __RNvMs_NtCsknDSj2gI8Pz_4gpui5colorNtB4_4Rgba7opacity(v1,v4 + 0x2b8);
        v2 = 0x10780522b;
        v3 = 7;
      }
      else {
        __RNvMs_NtCsknDSj2gI8Pz_4gpui5colorNtB4_4Rgba7opacity(v1,v4 + 0x318);
        v2 = 0x107805228;
        v3 = 3;
      }
    }
    else {
      __RNvMs_NtCsknDSj2gI8Pz_4gpui5colorNtB4_4Rgba7opacity(v1,v4 + 0x228);
      v2 = 0x107805220;
      v3 = 8;
    }
  }
  else if (a1) { // branch-flip
    if (a1 != 1) { // branch-flip
      __RNvMs_NtCsknDSj2gI8Pz_4gpui5colorNtB4_4Rgba7opacity(v1,v4 + 0x1f8);
      v2 = 0x107805217;
      v3 = 9;
    }
    else {
      __RNvMs_NtCsknDSj2gI8Pz_4gpui5colorNtB4_4Rgba7opacity(v1,v4 + 0x1f8);
      v2 = 0x107805214;
      v3 = 3;
    }
  }
  else {
    *(unsigned __int128 *)v1 = *(char (*)[16])(*(long *)__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a2) + 0x3dc);
    v2 = 0x107805210;
    v3 = 4;
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&a0->field_0xc[4],v2,v3);
  a0->field_0x60 = 0;
  a0->field_0x8 = 3;
  a0->field_0x88 = 0xffff;
  a0->field_0x74 = 0;
  a0->field_0x4c = 0;
  a0->field_0x0 = 0;
  a0->field_0x8a = 0;
  a0->field_0x28 = 0;
  a0->field_0x38 = 1;
  *(unsigned long *)a0->field_0x3c = *(unsigned long *)v1;
  *(unsigned long *)&a0->field_0x3c[8] = *(unsigned long *)&v1[8];
  return;
}
