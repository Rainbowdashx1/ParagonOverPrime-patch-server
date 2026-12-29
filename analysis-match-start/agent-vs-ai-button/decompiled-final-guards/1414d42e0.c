// Entry: 1414d42e0
// Requested addresses: 1414d42e0
// Status: ok

undefined8 FUN_1414d42e0(longlong param_1,undefined8 *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  char cVar5;
  longlong lVar6;
  undefined8 *puVar7;
  longlong lVar8;
  undefined1 auStack_28 [8];
  longlong *plStack_20;
  
  if ((*(longlong *)(param_1 + 0x28) != -1) && (cVar5 = FUN_1414ee360(), cVar5 != '\0')) {
    lVar6 = *(longlong *)(param_1 + 0x48);
    lVar8 = (longlong)*(int *)(param_1 + 0x50) * 0x80 + lVar6;
    for (; lVar6 != lVar8; lVar6 = lVar6 + 0x80) {
      if (*(char *)(lVar6 + 0x4e) != '\0') {
        puVar7 = (undefined8 *)
                 FUN_141ca3870(auStack_28,&UNK_144b7f240,&UNK_144b7f220,&UNK_144b7f1d0);
        uVar4 = *param_2;
        *param_2 = *puVar7;
        *puVar7 = uVar4;
        uVar4 = param_2[1];
        param_2[1] = puVar7[1];
        puVar7[1] = uVar4;
        *(undefined4 *)(param_2 + 2) = *(undefined4 *)(puVar7 + 2);
        if (plStack_20 != (longlong *)0x0) {
          LOCK();
          plVar1 = plStack_20 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_20)(plStack_20);
            LOCK();
            piVar2 = (int *)((longlong)plStack_20 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plStack_20 + 8))(plStack_20,1);
            }
          }
        }
        return 0;
      }
    }
  }
  return 1;
}


