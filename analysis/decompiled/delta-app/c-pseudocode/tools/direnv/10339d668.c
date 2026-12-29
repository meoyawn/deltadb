// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::direnv::find_applicable_envrc
// Address: 0x10339d668; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsjRfj4QlNGuc_5tools6direnv21find_applicable_envrc(long *a0,long a1,unsigned long a2)
{
  long v1; // stack - 0x60 | x23
  long v2; // stack - 0x68 | x1
  unsigned __int128 v3; // x1:x0
  long v4; // d0 | stack - 0x60 | stack - 0x80 | x23
  long v5; // q0 | stack - 0x58 | stack - 0x78 | x1
  
  do {
    v3 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(a1,a2);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v2,a1,a2,0x107e8f14a,6);
    v1 = v4;
    if (__RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path7is_file(v4,v5) & 1) { // branch-flip
      if (v2 != -1) {
        a0[1] = v4;
        a0[2] = v5;
        goto label_10339d720;
      }
    }
    else if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v2,1);
    a2 = SUB168(v3,8);
    a1 = SUB168(v3,0);
  } while (SUB168(v3,0));
  v2 = -1;
label_10339d720:
  *a0 = v2;
  return;
}
