
ulonglong FUN_141cef720(undefined8 param_1,undefined8 param_2,longlong param_3)

{
  uint *puVar1;
  int *piVar2;
  uint uVar3;
  int iVar4;
  longlong *plVar5;
  ulonglong in_RAX;
  ulonglong uVar6;
  
  plVar5 = *(longlong **)(param_3 + 8);
  if (plVar5 == (longlong *)0x0) {
    return in_RAX & 0xffffffffffffff00;
  }
  LOCK();
  puVar1 = (uint *)(plVar5 + 1);
  uVar3 = *puVar1;
  uVar6 = (ulonglong)uVar3;
  *puVar1 = *puVar1 - 1;
  UNLOCK();
  if (uVar3 == 1) {
    uVar6 = (**(code **)*plVar5)(plVar5);
    LOCK();
    piVar2 = (int *)((longlong)plVar5 + 0xc);
    iVar4 = *piVar2;
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (iVar4 == 1) {
      uVar6 = (**(code **)(*plVar5 + 8))(plVar5,1);
    }
  }
  return uVar6 & 0xffffffffffffff00;
}

