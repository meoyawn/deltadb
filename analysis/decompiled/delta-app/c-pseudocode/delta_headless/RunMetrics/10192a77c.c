// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_headless::RunMetrics>::record_model_request
// Address: 0x10192a77c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_CsltTK35yF6pL_14delta_headlessNtB5_10RunMetrics20record_model_request(struct_60 *a0,struct_59 *a1)
{
  unsigned long v1; // x8 | x9
  unsigned long v2; // x10 | x8
  unsigned long v3; // x10 | x9
  long v4; // x1
  char v5 [16]; // d1 | q0 | q1
  unsigned long v6; // q0 | x8
  
  v1 = a0->field_0x38 + 1;
  if (a0->field_0x38 == 0xffffffffffffffff)
    v1 = 0xffffffffffffffff;
  a0->field_0x38 = v1;
  v3 = a1->field_0x58;
  v1 = a0->field_0x0 + a1->field_0x50;
  if (CARRY8(a0->field_0x0,a1->field_0x50))
    v1 = 0xffffffffffffffff;
  a0->field_0x0 = v1;
  *(unsigned long *)v5 = a1[1].field_0x0;
  *(unsigned long *)&v5[8] = a1[1].field_0x8;
  *(unsigned __int128 *)v5 = NEON_uqadd(*&a0->field_0x8,*(unsigned __int128 *)v5,8);
  *&a0->field_0x8 = *(unsigned __int128 *)v5;
  v2 = a0->field_0x18 + v3;
  if (CARRY8(a0->field_0x18,v3))
    v2 = 0xffffffffffffffff;
  v6 = SUB168(*(unsigned __int128 *)v5,8);
  v3 = v1 + SUB168(*(unsigned __int128 *)v5,0);
  if (CARRY8(v1,SUB168(*(unsigned __int128 *)v5,0)))
    v3 = 0xffffffffffffffff;
  v1 = v3 + v6;
  if (CARRY8(v3,v6))
    v1 = 0xffffffffffffffff;
  a0->field_0x18 = v2;
  a0->field_0x20 = v1;
  v3 = v1 + v2;
  if (CARRY8(v1,v2))
    v3 = 0xffffffffffffffff;
  a0->field_0x28 = v3;
  if (v1) { // branch-flip
    *(double *)a0->field_0x30 = (double)v6 / (double)v1;
    v4 = a1->field_0x0;
  }
  else {
    *(unsigned long *)a0->field_0x30 = 0;
    v4 = a1->field_0x0;
  }
  if (v4)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x8,v4,1);
  if (a1->field_0x18)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x20,a1->field_0x18,1);
  if (a1->field_0x30) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x38,a1->field_0x30,1); // tail-call
    return;
  }
  return;
}
