// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::notification_sound::macos::play
// Address: 0x100dfdf24; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtCs8hsSsqM5tuH_9delta_app18notification_sound5macos4play(mut a0: u64, mut a1: u64, mut a2: u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x40 | x8
  let mut v2: [u64; 3]; // stack - 0x58
  let mut v3: [u8; 16]; // stack - 0x30
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: *mut i64; // stack - 0x38 | x8
  
  v2[0] = 0xffffffffffffffff;
  __RINvNtNtCs82bWklYMk3w_3std6thread9lifecycle15spawn_uncheckedNCNvNtNtCs8hsSsqM5tuH_9delta_app18notification_sound5macos4play0uEB14_(&mut v1,v2,0,a2,0,0);
  if SUB168(v1,0) == 0 {
    v1 = CONCAT88(SUB168(v1,8),SUB168(v1,8));
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107810b1b,0x16,&mut v1,0x10955feb8,0x10955fb30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  __RNvXs1_NtNtNtCs82bWklYMk3w_3std3sys6thread4unixNtB5_6ThreadNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v3);
  v4 = *v1;
  *v1 = v4 + -1;
  LORelease();
  if v4 != 1 { // branch-flip
    v4 = *v5;
    *v5 = v4 + -1;
    LORelease();
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs82bWklYMk3w_3std6thread6thread5InnerNtNtBM_5alloc6SystemE9drop_slowBM_(&mut v1);
    v4 = *v5;
    *v5 = v4 + -1;
    LORelease();
  }
  if v4 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtCs82bWklYMk3w_3std6thread9lifecycle6PacketuEE9drop_slowCs1IwUtxixJiE_13crash_handler(&mut v1 as u64 | 8);
  return;
}
