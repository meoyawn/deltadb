// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::file_tree::FileContents>::clean_text
// Address: 0x106056a64; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs6_NtCs3D23YHuNlAj_7deltadb9file_treeNtB5_12FileContents10clean_text(mut a0: *mut struct_0)
{
  let mut v1: i64; // stack - 0x40 | x20
  let mut v2: i64; // stack - 0x38 | x21
  let mut v3: i64; // stack - 0x48 | x8
  let mut v4: i64; // stack - 0x40 | x20 | x9
  let mut v5: i64; // stack - 0x38 | x10 | x21
  
  __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v3);
  if v3 == 1 {
    (*a0).field_0x0 = -2;
    return;
  }
  v2 = v5;
  v1 = v4;
  __RNvNtCs3D23YHuNlAj_7deltadb9file_tree21classify_line_endings(&mut v3,v4,v5);
  if v3 != -2 {
    if v3 == -1 {
      v5 = v2;
      v4 = v1;
    }
    (*a0).field_0x0 = v3;
    (*a0).field_0x8 = v4;
    (*a0).field_0x10 = v5;
    (*a0).field_0x18 = v3 != -1;
    return;
  }
  (*a0).field_0x0 = -2;
  return;
}
