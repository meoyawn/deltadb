// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::item_projector::comments::SentComments>::resend
// Address: 0x1052004a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtNtCsd3o7nXBhynO_6thread14item_projector8commentsNtB2_12SentComments6resend(mut a0: *mut ()) -> bool
{
  let mut v1: i64; // x0
  
  v1 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtNtCsd3o7nXBhynO_6thread14item_projector8comments11SentCommentINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_muteEB1w_(a0 as i64 + 0x18);
  if v1 != 0 {
    *((v1 + 0x2b0) as *mut u8) = 1;
    *((a0 as i64 + 0x60) as *mut u8) = 1;
  }
  return v1 != 0;
}
