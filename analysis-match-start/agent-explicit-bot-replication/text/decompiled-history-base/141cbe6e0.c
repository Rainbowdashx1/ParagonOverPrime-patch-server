
uint FUN_141cbe6e0(undefined8 param_1,undefined8 param_2)

{
  int iVar1;
  uint uVar2;
  
  iVar1 = wcsncmp(param_2,&UNK_144ef3a30,9);
  if (iVar1 != 0) {
    uVar2 = wcsncmp(param_2,&UNK_144ef3a48,7);
    if (uVar2 != 0) {
      return uVar2 & 0xffffff00;
    }
  }
  return 1;
}

