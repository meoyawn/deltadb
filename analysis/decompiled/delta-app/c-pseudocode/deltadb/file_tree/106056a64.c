// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::file_tree::FileContents>::clean_text
// Address: 0x106056a64; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs6_NtCs3D23YHuNlAj_7deltadb9file_treeNtB5_12FileContents10clean_text(struct_0 *a0)
{
  long v1; // stack - 0x40 | x20
  long v2; // stack - 0x38 | x21
  long v3; // stack - 0x48 | x8
  long v4; // stack - 0x40 | x20 | x9
  long v5; // stack - 0x38 | x10 | x21
  
  __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&v3);
  if (v3 == 1) {
    a0->field_0x0 = -2;
    return;
  }
  v2 = v5;
  v1 = v4;
  __RNvNtCs3D23YHuNlAj_7deltadb9file_tree21classify_line_endings(&v3,v4,v5);
  if (v3 != -2) {
    if (v3 == -1) {
      v5 = v2;
      v4 = v1;
    }
    a0->field_0x0 = v3;
    a0->field_0x8 = v4;
    a0->field_0x10 = v5;
    a0->field_0x18 = v3 != -1;
    return;
  }
  a0->field_0x0 = -2;
  return;
}
