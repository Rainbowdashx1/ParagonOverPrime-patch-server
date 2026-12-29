
longlong FUN_141ca99c0(longlong param_1)

{
  longlong lVar1;
  
  lVar1 = *(longlong *)(param_1 + 8);
  if (lVar1 == 0) {
    lVar1 = param_1 + 0x38;
  }
  return lVar1;
}

