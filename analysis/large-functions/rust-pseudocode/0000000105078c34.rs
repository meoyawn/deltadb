// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105078c34
// Symbol: __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector5build
// Demangled: <thread::item_projector::ItemProjector>::build

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector5build(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: *mut ())
{
  let mut v1: *mut i64; // x0 | x20
  let mut v2: *mut (); // stack - 0x6838 | x20 | x3
  let mut v3: i64; // x0 | x26 | x8 | x9
  let mut v4: [u8; 16]; // x1:x0
  
  v2 = a3;
  v1 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v1[2] as *mut u8) != 0x1 { // branch-flip
    v4 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v3 = SUB168(v4,0);
    v1[1] = SUB168(v4,8);
    *(&mut v1[2] as *mut u8) = 1;
  }
  else {
    v3 = *v1;
    v2 = a3;
  }
  *v1 = v3 + 1;
  v3 = 2;
  if 2 <= *((v2 as i64 + 200) as *mut u64) {
    v3 = *((v2 as i64 + 200) as *mut u64) - 2;
  }
  (*((*((v3 * 2 + 0x1090e8380) as *mut u16) as u64 * 4 + 0x105078d40) as *mut *const ()))(); // jump-as-call
  return;
}