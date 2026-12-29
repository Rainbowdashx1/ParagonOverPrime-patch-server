// Entry: 1414ee4d0
// Requested addresses: 1414ee4d0
// Status: ok

undefined1 FUN_1414ee4d0(longlong param_1)

{
  char cVar1;
  
  if (*(longlong *)(param_1 + 0x28) != -1) {
    cVar1 = FUN_1414ee360();
    if (cVar1 == '\0') {
      return 1;
    }
  }
  return 0;
}


