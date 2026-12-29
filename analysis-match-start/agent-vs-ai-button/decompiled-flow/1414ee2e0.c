// Entry: 1414ee2e0
// Requested addresses: 1414ee2e0
// Status: ok

undefined1 FUN_1414ee2e0(void)

{
  longlong lVar1;
  
  lVar1 = FUN_1414e04a0();
  lVar1 = *(longlong *)(lVar1 + 0x140);
  if ((lVar1 == 0) || ((*(char *)(lVar1 + 0x28) == '\0' && (*(char *)(lVar1 + 0x2a) == '\0')))) {
    return 0;
  }
  return 1;
}


