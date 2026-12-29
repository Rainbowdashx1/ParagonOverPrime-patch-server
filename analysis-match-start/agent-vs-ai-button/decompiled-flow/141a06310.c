// Entry: 141a06310
// Requested addresses: 141a06310
// Status: ok

bool FUN_141a06310(void)

{
  char cVar1;
  longlong lVar2;
  
  lVar2 = FUN_1419f9b10();
  if (lVar2 == 0) {
    return false;
  }
  cVar1 = *(char *)(lVar2 + 0x301);
  return cVar1 == '\x01' || (cVar1 == '\v' || cVar1 == '\x02');
}


