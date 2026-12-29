// Entry: 1415f8100
// Status: ok

void FUN_1415f8100(undefined8 *param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  char cVar5;
  longlong lVar6;
  undefined8 *puVar7;
  undefined8 uVar8;
  undefined1 auStackX_10 [8];
  longlong alStack_48 [2];
  undefined1 auStack_38 [8];
  longlong *plStack_30;
  undefined1 auStack_20 [8];
  longlong *plStack_18;
  
  lVar4 = *param_2;
  if (lVar4 != 0) {
    lVar6 = FUN_141acd920();
    iVar3 = *(int *)(lVar6 + 0x38);
    if ((iVar3 <= *(int *)(*(longlong *)(lVar4 + 0x10) + 0x38)) &&
       (*(longlong *)(*(longlong *)(*(longlong *)(lVar4 + 0x10) + 0x30) + (longlong)iVar3 * 8) ==
        lVar6 + 0x30)) {
      *(undefined1 *)(lVar4 + 0x231) = 0;
      cVar5 = FUN_141a65c80(*param_1,CONCAT71((int7)(int3)((uint)iVar3 >> 8),8));
      if ((cVar5 == '\0') && (cVar5 = FUN_141a65c80(*param_1,9), cVar5 == '\0')) {
        puVar7 = (undefined8 *)func_0x0001415c90b0(lVar4,auStackX_10);
        puVar7 = (undefined8 *)FUN_141a581c0(auStack_38,*param_1,*puVar7);
        lVar6 = *(longlong *)(lVar4 + 0x788);
        uVar8 = *(undefined8 *)(lVar6 + 0x448);
        *(undefined8 *)(lVar6 + 0x448) = *puVar7;
        *puVar7 = uVar8;
        uVar8 = *(undefined8 *)(lVar6 + 0x450);
        *(undefined8 *)(lVar6 + 0x450) = puVar7[1];
        puVar7[1] = uVar8;
        *(undefined4 *)(lVar6 + 0x458) = *(undefined4 *)(puVar7 + 2);
        if (plStack_30 != (longlong *)0x0) {
          LOCK();
          plVar1 = plStack_30 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_30)(plStack_30);
            LOCK();
            piVar2 = (int *)((longlong)plStack_30 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plStack_30 + 8))(plStack_30,1);
            }
          }
        }
      }
      else {
        uVar8 = (**(code **)(*(longlong *)param_1[1] + 0x690))((longlong *)param_1[1],alStack_48);
        puVar7 = (undefined8 *)FUN_141ca4b90(auStack_20,uVar8);
        lVar6 = *(longlong *)(lVar4 + 0x788);
        uVar8 = *(undefined8 *)(lVar6 + 0x448);
        *(undefined8 *)(lVar6 + 0x448) = *puVar7;
        *puVar7 = uVar8;
        uVar8 = *(undefined8 *)(lVar6 + 0x450);
        *(undefined8 *)(lVar6 + 0x450) = puVar7[1];
        puVar7[1] = uVar8;
        *(undefined4 *)(lVar6 + 0x458) = *(undefined4 *)(puVar7 + 2);
        if (plStack_18 != (longlong *)0x0) {
          LOCK();
          plVar1 = plStack_18 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_18)(plStack_18);
            LOCK();
            piVar2 = (int *)((longlong)plStack_18 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plStack_18 + 8))(plStack_18,1);
            }
          }
        }
        if (alStack_48[0] != 0) {
          FUN_141ca4720();
        }
      }
      FUN_143585320(*param_1,lVar4);
    }
  }
  return;
}


