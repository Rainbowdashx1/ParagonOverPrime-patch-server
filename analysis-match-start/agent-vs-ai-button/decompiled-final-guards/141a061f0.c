// Entry: 141a061f0
// Requested addresses: 141a061f0
// Status: ok

byte FUN_141a061f0(undefined8 param_1,byte *param_2)

{
  char cVar1;
  char cVar2;
  longlong lVar3;
  undefined8 uVar4;
  
  lVar3 = func_0x00014153d070();
  *param_2 = *param_2 & *(int *)(lVar3 + 0x268) < 1;
  uVar4 = FUN_1414e04a0(param_1);
  cVar1 = FUN_1414ee2e0(uVar4);
  *param_2 = *param_2 & cVar1 == '\0';
  lVar3 = FUN_1419f9b10(param_1);
  if (lVar3 == 0) {
    return *param_2;
  }
  cVar1 = *(char *)(lVar3 + 0x301);
  if (cVar1 != '\v') {
    *param_2 = *param_2 & cVar1 == '\x02';
    lVar3 = func_0x0001414e1470(param_1);
    *param_2 = *param_2 & *(longlong *)(lVar3 + 0x28) != -1;
  }
  lVar3 = func_0x0001414e1470(param_1);
  if (*(longlong *)(lVar3 + 0x28) != -1) {
    uVar4 = func_0x0001414e1470(param_1);
    cVar2 = FUN_1414ee360(uVar4);
    *param_2 = *param_2 & cVar2 == '\0';
    if (cVar1 == '\x02') {
      uVar4 = func_0x0001414e1470(param_1);
      cVar1 = FUN_1414ee4d0(uVar4);
      if (cVar1 != '\0') {
        uVar4 = func_0x0001414e1470(param_1);
        lVar3 = FUN_1414e0a30(uVar4);
        if (lVar3 != 0) {
          *param_2 = *param_2 & *(byte *)(lVar3 + 0x4d);
        }
      }
    }
  }
  return *param_2;
}


