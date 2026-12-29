// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::seal::SealedBoundary<deltadb::delta::DeltaId>>::cmp::<delta_collections::allocator::ArcAllocator>
// Address: 0x1023a91e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs9_NtCs3D23YHuNlAj_7deltadb4sealINtB6_14SealedBoundaryNtNtB8_5delta7DeltaIdE3cmpNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs9gzNNEMJy83_12delta_runner(mut a0: *mut struct_6, mut a1: *mut struct_7, mut a2: u64) -> u64 // return-dupe x2, early-return
{
  let mut v1: u8; // w19 | w8
  let mut v2: u8; // w20
  let mut v3: u64; // d0 | stack - 0x80
  let mut v4: u64; // d0 | stack - 0x50
  let mut v5: u64; // x0
  let mut v6: [u8; 16]; // b1 | d1 | h1 | q1 | s1 | stack - 0x40
  let mut v7: [u8; 16]; // b2 | d2 | h2 | q2 | s2 | stack - 0x60
  let mut v8: u64; // q0 | stack - 0x78
  let mut v9: u64; // d1 | stack - 0x70
  let mut v10: u64; // q1 | stack - 0x68
  let mut v11: u64; // q0 | stack - 0x48
  let mut v12: [u8; 16]; // q0 | stack - 0x30
  
  v1 = (*a1).field_0x0;
  if (*a0).field_0x0 == b'\0' {
    if v1 != b'\0' {
      return 0xff;
    }
    return 0;
  }
  if (*a0).field_0x0 != 0x1 {
    if v1 != 0x2 {
      return 1;
    }
    return 0;
  }
  if v1 == b'\0' {
    return 1;
  }
  if v1 != 0x1 {
    return 0xff;
  }
  v3 = (*a0).field_0x8;
  v8 = (*a0).field_0x10;
  v9 = (*a0).field_0x18;
  v10 = (*a0).field_0x20;
  v7[0] = a0[1].field_0x0;
  v7[1] = a0[1].field_0x1;
  v7[2] = a0[1].field_0x2[0];
  v7[3] = a0[1].field_0x2[1];
  v7[4] = a0[1].field_0x2[2];
  v7[5] = a0[1].field_0x2[3];
  v7[6] = a0[1].field_0x2[4];
  v7[7] = a0[1].field_0x2[5];
  v7._8_8_ = a0[1].field_0x8;
  v1 = (*a0).field_0x1;
  v4 = (*a1).field_0x8;
  v11 = (*a1).field_0x10;
  v6[0] = a1[1].field_0x0;
  v6[1] = a1[1].field_0x1;
  v6[2] = a1[1].field_0x2[0];
  v6[3] = a1[1].field_0x2[1];
  v6[4] = a1[1].field_0x2[2];
  v6[5] = a1[1].field_0x2[3];
  v6[6] = a1[1].field_0x2[4];
  v6[7] = a1[1].field_0x2[5];
  v6._8_8_ = a1[1].field_0x8;
  v12._0_16_ = *(&mut a1[1].field_0x10 as *mut [u8; 16]);
  v2 = (*a1).field_0x1;
  v5 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs9gzNNEMJy83_12delta_runner(a2,&mut v3,&mut v4);
  if v5 & 0xff != 0 {
    if v5 as u32 & 0xff != 0xfe {
      return v5;
    }
    return 0xfe;
  }
  if v1 != b'\0' {
    if v2 & 1 != 0 {
      return 0;
    }
    return 0xff;
  }
  if v2 & 1 == 0 {
    return 0;
  }
  return 1;
}
