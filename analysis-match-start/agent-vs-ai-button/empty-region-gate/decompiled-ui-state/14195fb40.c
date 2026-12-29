// Entry: 14195fb40
// Requested addresses: 14195fb40
// Status: ok

void FUN_14195fb40(longlong param_1,undefined1 param_2,longlong *param_3)

{
  longlong *plVar1;
  char cVar2;
  longlong lVar3;
  undefined8 uVar4;
  undefined1 auStack_18 [16];
  
  *(undefined1 *)(param_1 + 0x358) = param_2;
  lVar3 = FUN_14153d080();
  if (lVar3 != 0) {
    uVar4 = FUN_140805450(auStack_18,param_3);
    cVar2 = FUN_14153f490(lVar3,uVar4);
    if (cVar2 != '\0') {
      plVar1 = *(longlong **)(param_1 + 0x2d8);
      if (*(char *)(param_1 + 0x358) == '\0') {
        (**(code **)(*plVar1 + 0x280))(plVar1,1);
      }
      else {
        (**(code **)(*plVar1 + 0x280))(plVar1,0);
        FUN_14318fc70(*(undefined8 *)(param_1 + 0x2d8),0);
      }
    }
  }
  if (*param_3 != 0) {
    FUN_141ca4720();
  }
  return;
}


