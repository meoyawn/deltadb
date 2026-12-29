// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::seal::SealedBoundary<deltadb::delta::DeltaId>>::cmp::<delta_collections::allocator::ArcAllocator>
// Address: 0x1023a91e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RINvMs9_NtCs3D23YHuNlAj_7deltadb4sealINtB6_14SealedBoundaryNtNtB8_5delta7DeltaIdE3cmpNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs9gzNNEMJy83_12delta_runner(struct_6 *a0,struct_7 *a1,unsigned long a2) // return-dupe x2, early-return
{
  char v1; // w19 | w8
  unsigned char v2; // w20
  unsigned long v3; // d0 | stack - 0x80
  unsigned long v4; // d0 | stack - 0x50
  unsigned long v5; // x0
  char v6 [16]; // b1 | d1 | h1 | q1 | s1 | stack - 0x40
  char v7 [16]; // b2 | d2 | h2 | q2 | s2 | stack - 0x60
  unsigned long v8; // q0 | stack - 0x78
  unsigned long v9; // d1 | stack - 0x70
  unsigned long v10; // q1 | stack - 0x68
  unsigned long v11; // q0 | stack - 0x48
  char v12 [16]; // q0 | stack - 0x30
  
  v1 = a1->field_0x0;
  if (!a0->field_0x0) {
    if (v1)
      return 0xff;
    return 0;
  }
  if (a0->field_0x0 != '\x01') {
    if (v1 != '\x02')
      return 1;
    return 0;
  }
  if (!v1)
    return 1;
  if (v1 != '\x01')
    return 0xff;
  v3 = a0->field_0x8;
  v8 = a0->field_0x10;
  v9 = a0->field_0x18;
  v10 = a0->field_0x20;
  v7[0] = a0[1].field_0x0;
  v7[1] = a0[1].field_0x1;
  v7[2] = a0[1].field_0x2[0];
  v7[3] = a0[1].field_0x2[1];
  v7[4] = a0[1].field_0x2[2];
  v7[5] = a0[1].field_0x2[3];
  v7[6] = a0[1].field_0x2[4];
  v7[7] = a0[1].field_0x2[5];
  *(unsigned long *)&v7[8] = a0[1].field_0x8;
  v1 = a0->field_0x1;
  v4 = a1->field_0x8;
  v11 = a1->field_0x10;
  v6[0] = a1[1].field_0x0;
  v6[1] = a1[1].field_0x1;
  v6[2] = a1[1].field_0x2[0];
  v6[3] = a1[1].field_0x2[1];
  v6[4] = a1[1].field_0x2[2];
  v6[5] = a1[1].field_0x2[3];
  v6[6] = a1[1].field_0x2[4];
  v6[7] = a1[1].field_0x2[5];
  *(unsigned long *)&v6[8] = a1[1].field_0x8;
  *(unsigned __int128 *)v12 = *(char (*)[16])&a1[1].field_0x10;
  v2 = a1->field_0x1;
  v5 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE25cmp_fragment_id_positionsCs9gzNNEMJy83_12delta_runner(a2,&v3,&v4);
  if (v5 & 0xff) {
    if (((unsigned int)v5 & 0xff) != 0xfe)
      return v5;
    return 0xfe;
  }
  if (v1) {
    if (v2 & 1)
      return 0;
    return 0xff;
  }
  if (!(v2 & 1))
    return 0;
  return 1;
}
