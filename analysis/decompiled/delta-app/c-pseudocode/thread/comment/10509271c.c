// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::comment::escape_comment_text
// Address: 0x10509271c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsd3o7nXBhynO_6thread7comment19escape_comment_text(unsigned long a0,unsigned long a1,unsigned long a2)
{
  long v1; // stack - 0x60 | x1
  long v2; // stack - 0x48 | x1
  unsigned long v3; // stack - 0x58 | x20
  unsigned long v4; // stack - 0x50 | x2
  unsigned long v5; // stack - 0x40 | x19
  unsigned long v6; // stack - 0x38 | x2
  
  __RINvMs3_NtCshxvaOLs88l5_5alloc3stre7replacecECsd3o7nXBhynO_6thread(&v2,a1,a2,0x26,0x1090e8d2b,5);
  __RINvMs3_NtCshxvaOLs88l5_5alloc3stre7replacecECsd3o7nXBhynO_6thread(&v1,v5,v6,0x3c,0x1090e8d30,4);
  __RINvMs3_NtCshxvaOLs88l5_5alloc3stre7replacecECsd3o7nXBhynO_6thread(a0,v3,v4,0x3e,0x1090e8d34,4);
  if (v1)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v1,1);
  if (v2) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v2,1); // tail-call
    return;
  }
  return;
}
