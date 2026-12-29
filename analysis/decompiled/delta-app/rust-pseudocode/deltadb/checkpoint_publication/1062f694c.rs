// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::checkpoint_publication::CheckpointPublicationPhase>::from_sql
// Address: 0x1062f694c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs3D23YHuNlAj_7deltadb22checkpoint_publicationNtB4_26CheckpointPublicationPhase8from_sql(mut a0: *mut u8, mut a1: u64)
{
  let mut v1: u64; // stack - 0x28 | x0
  let mut v2: *mut u64; // stack - 0x20 | x10
  let mut v3: *mut *const (); // stack - 0x18
  
  match a1 { // branch-flip
    0 => {
      a0[1] = 0;
      *a0 = 0;
      return;
    }
    1 => {
      a0[1] = 1;
      *a0 = 0;
      return;
    }
    2 => {
      a0[1] = 2;
      *a0 = 0;
      return;
    }
    3 => {
      a0[1] = 3;
      *a0 = 0;
      return;
    }
    4 => {
      a0[1] = 4;
      *a0 = 0;
      return;
    }
    5 => {
      a0[1] = 5;
      *a0 = 0;
      return;
    }
    _ => {
      v2 = &mut v1;
      v3 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
      v1 = a1;
      *(&mut a0[8] as *mut u64) = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943d674,&mut v2);
      *a0 = 1;
      return;
    }
    
  }
}
