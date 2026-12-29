// Entry: 1415f8270
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1415f8270(longlong *param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  bool bVar6;
  longlong lVar7;
  undefined8 *puVar8;
  undefined8 uVar9;
  undefined8 *puVar10;
  undefined8 *puVar11;
  undefined1 auStackX_10 [16];
  undefined1 auStackX_20 [8];
  undefined1 auStack_148 [32];
  undefined4 *puStack_128;
  undefined4 uStack_120;
  longlong lStack_118;
  undefined1 auStack_110 [8];
  undefined8 uStack_108;
  longlong *plStack_100;
  undefined4 uStack_f8;
  undefined8 uStack_f0;
  longlong lStack_e8;
  undefined1 auStack_e0 [8];
  longlong *plStack_d8;
  undefined1 auStack_d0 [8];
  longlong *plStack_c8;
  undefined1 auStack_b8 [8];
  longlong *plStack_b0;
  undefined1 auStack_a0 [16];
  undefined1 auStack_90 [40];
  undefined1 auStack_68 [8];
  undefined1 *puStack_60;
  undefined4 uStack_50;
  undefined4 uStack_48;
  undefined4 uStack_44;
  undefined8 uStack_40;
  longlong *plStack_38;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  char cStack_28;
  ulonglong uStack_20;
  
  lVar4 = *param_2;
  if (lVar4 != 0) {
    puStack_60 = (undefined1 *)0x1415f14e0;
    lVar7 = FUN_141acd920();
    if ((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar4 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar4 + 0x10) + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8)
        == lVar7 + 0x30)) {
      *(undefined1 *)(lVar4 + 0x231) = 0;
      puStack_60 = (undefined1 *)0x1415f151a;
      puVar8 = (undefined8 *)func_0x0001415c90b0(lVar4,auStackX_10);
      puStack_60 = (undefined1 *)0x1415f152a;
      puVar8 = (undefined8 *)FUN_141a581c0(&plStack_38,*param_1,*puVar8);
      lVar7 = *(longlong *)(lVar4 + 0x788);
      uVar9 = *(undefined8 *)(lVar7 + 0x448);
      *(undefined8 *)(lVar7 + 0x448) = *puVar8;
      *puVar8 = uVar9;
      uVar9 = *(undefined8 *)(lVar7 + 0x450);
      *(undefined8 *)(lVar7 + 0x450) = puVar8[1];
      puVar8[1] = uVar9;
      *(undefined4 *)(lVar7 + 0x458) = *(undefined4 *)(puVar8 + 2);
      plVar5 = (longlong *)CONCAT44(uStack_2c,uStack_30);
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar5 + 1;
        lVar7 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar7 == 1) {
          puStack_60 = (undefined1 *)0x1415f1589;
          (**(code **)*plVar5)(plVar5);
          LOCK();
          piVar2 = (int *)((longlong)plVar5 + 0xc);
          iVar3 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            puStack_60 = (undefined1 *)0x1415f159e;
            (**(code **)(*plVar5 + 8))(plVar5,1);
          }
        }
      }
      if ((char)param_1[2] != '\0') {
        param_1 = (longlong *)*param_1;
        uStack_20 = _DAT_146061e68 ^ (ulonglong)auStack_148;
        if (((*(byte *)((longlong)param_1 + 0x294) & 4) == 0) && ((char)param_1[0x1e] != '\x03')) {
          FUN_141d7df70(auStack_110,&UNK_1445f4818,1);
          lStack_118 = param_1[3];
          puVar8 = (undefined8 *)FUN_141ca4b20(auStack_68,&lStack_118);
          uVar9 = FUN_141ca3870(auStack_b8,&UNK_145394a80,&UNK_145394a60,&UNK_145394a20);
          puVar10 = (undefined8 *)FUN_141cc5630(auStack_a0,uVar9);
          uStack_40 = *puVar8;
          plStack_38 = (longlong *)puVar8[1];
          uStack_50 = 4;
          if (plStack_38 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_38 + 1) = (int)plStack_38[1] + 1;
            UNLOCK();
          }
          uStack_30 = *(undefined4 *)(puVar8 + 2);
          cStack_28 = '\x01';
          puStack_128 = (undefined4 *)0x0;
          uStack_120 = 1;
          FUN_1408131c0(&puStack_128,1);
          *puStack_128 = uStack_50;
          *(ulonglong *)(puStack_128 + 2) = CONCAT44(uStack_44,uStack_48);
          *(ulonglong *)(puStack_128 + 2) = CONCAT44(uStack_44,uStack_48);
          puStack_128[2] = uStack_48;
          *(ulonglong *)(puStack_128 + 2) = CONCAT44(uStack_44,uStack_48);
          *(undefined1 *)(puStack_128 + 10) = 0;
          if (cStack_28 != '\0') {
            *(undefined8 *)(puStack_128 + 4) = uStack_40;
            *(longlong **)(puStack_128 + 6) = plStack_38;
            if (plStack_38 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_38 + 1) = (int)plStack_38[1] + 1;
              UNLOCK();
            }
            puStack_128[8] = uStack_30;
            *(undefined1 *)(puStack_128 + 10) = 1;
          }
          uStack_f0 = *puVar10;
          lStack_e8 = puVar10[1];
          if (lStack_e8 != 0) {
            LOCK();
            *(int *)(lStack_e8 + 8) = *(int *)(lStack_e8 + 8) + 1;
            UNLOCK();
          }
          puVar11 = (undefined8 *)FUN_141ca38d0(auStack_d0,&uStack_f0,&puStack_128);
          uStack_108 = *puVar11;
          plStack_100 = (longlong *)puVar11[1];
          if (plStack_100 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_100 + 1) = (int)plStack_100[1] + 1;
            UNLOCK();
          }
          uStack_f8 = *(undefined4 *)(puVar11 + 2);
          if (plStack_c8 != (longlong *)0x0) {
            LOCK();
            plVar5 = plStack_c8 + 1;
            lVar4 = *plVar5;
            *(int *)plVar5 = (int)*plVar5 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
              (**(code **)*plStack_c8)(plStack_c8);
              LOCK();
              piVar2 = (int *)((longlong)plStack_c8 + 0xc);
              iVar3 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar3 == 1) {
                (**(code **)(*plStack_c8 + 8))(plStack_c8,1);
              }
            }
          }
          FUN_1408056c0(&puStack_128);
          plVar5 = plStack_38;
          if ((cStack_28 != '\0') && (cStack_28 = '\0', plStack_38 != (longlong *)0x0)) {
            LOCK();
            plVar1 = plStack_38 + 1;
            lVar4 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
              (**(code **)*plStack_38)(plStack_38);
              LOCK();
              piVar2 = (int *)((longlong)plVar5 + 0xc);
              iVar3 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar3 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5,1);
              }
            }
          }
          plVar5 = (longlong *)puVar10[1];
          if (plVar5 != (longlong *)0x0) {
            LOCK();
            plVar1 = plVar5 + 1;
            lVar4 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
              (**(code **)*plVar5)(plVar5);
              LOCK();
              piVar2 = (int *)((longlong)plVar5 + 0xc);
              iVar3 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar3 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5,1);
              }
            }
          }
          plVar5 = (longlong *)puVar8[1];
          if (plVar5 != (longlong *)0x0) {
            LOCK();
            plVar1 = plVar5 + 1;
            lVar4 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
              (**(code **)*plVar5)(plVar5);
              LOCK();
              piVar2 = (int *)((longlong)plVar5 + 0xc);
              iVar3 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar3 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5,1);
              }
            }
          }
          uVar9 = FUN_141cf3630(auStack_90,auStack_110);
          FUN_141d0ea90(uVar9,auStack_e0,&uStack_108);
          if (plStack_d8 != (longlong *)0x0) {
            plVar5 = plStack_d8 + 1;
            *(int *)plVar5 = (int)*plVar5 + -1;
            if ((int)*plVar5 == 0) {
              (**(code **)*plStack_d8)(plStack_d8);
              piVar2 = (int *)((longlong)plStack_d8 + 0xc);
              *piVar2 = *piVar2 + -1;
              if (*piVar2 == 0) {
                (**(code **)(*plStack_d8 + 8))(plStack_d8,1);
              }
            }
          }
          FUN_141cf3de0(auStack_90);
          plVar5 = plStack_100;
          if (plStack_100 != (longlong *)0x0) {
            LOCK();
            plVar1 = plStack_100 + 1;
            lVar4 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
              (**(code **)*plStack_100)(plStack_100);
              LOCK();
              piVar2 = (int *)((longlong)plVar5 + 0xc);
              iVar3 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar3 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5,1);
              }
            }
          }
          if (plStack_b0 != (longlong *)0x0) {
            LOCK();
            plVar5 = plStack_b0 + 1;
            lVar4 = *plVar5;
            *(int *)plVar5 = (int)*plVar5 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
              (**(code **)*plStack_b0)(plStack_b0);
              LOCK();
              piVar2 = (int *)((longlong)plStack_b0 + 0xc);
              iVar3 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar3 == 1) {
                (**(code **)(*plStack_b0 + 8))(plStack_b0,1);
              }
            }
          }
        }
        else {
          lVar7 = param_1[0x4a];
          if ((lVar7 == 0) || (*(longlong *)(lVar7 + 600) != 0)) {
            bVar6 = false;
          }
          else {
            bVar6 = true;
          }
          (**(code **)(*param_1 + 0x6e8))(param_1,lVar4);
          lVar4 = param_1[0x4a];
          if ((lVar4 != lVar7) || (bVar6)) {
            FUN_143ac8ec0(param_1,lVar4);
            FUN_1411ad590(param_1 + 0x4e,lVar4);
          }
        }
        FUN_1443f1b00(uStack_20 ^ (ulonglong)auStack_148);
        return;
      }
      puStack_60 = (undefined1 *)0x1415f15c9;
      puVar8 = (undefined8 *)func_0x0001415c90b0(lVar4,auStackX_20);
      puStack_60 = (undefined1 *)0x1415f15db;
      FUN_1417aa070(param_1[1],*puVar8,1,0);
      *(longlong *)(param_1[1] + 0x450) = lVar4;
      lVar7 = param_1[1];
      if (*(char *)(lVar7 + 0x42a) == '\0') {
        *(undefined1 *)(lVar7 + 0x42a) = *(undefined1 *)(*(longlong *)(lVar4 + 0x788) + 0x460);
        lVar7 = param_1[1];
      }
      puStack_60 = (undefined1 *)0x1415f161e;
      FUN_141712080(*(undefined8 *)(lVar4 + 0x788),*(undefined1 *)(lVar7 + 0x42a));
      *(undefined1 *)(lVar4 + 0x570) = *(undefined1 *)(param_1[1] + 0x42a);
      puStack_60 = (undefined1 *)0x1415f163b;
      FUN_1416a4220(*(undefined8 *)(lVar4 + 0x7c0));
      puStack_60 = (undefined1 *)0x1415f1649;
      FUN_141711f40(*(undefined8 *)(lVar4 + 0x7e0),0);
      puStack_60 = (undefined1 *)0x1415f1653;
      func_0x0001415c4a90(lVar4,0);
      lVar7 = param_1[1];
      if (*(char *)(lVar7 + 0x5ed) == '\0') {
        *(undefined1 *)(lVar7 + 0x5ed) = *(undefined1 *)(lVar4 + 0x958);
        lVar7 = param_1[1];
      }
      puStack_60 = (undefined1 *)0x1415f167d;
      FUN_141f88ac0(lVar4 + 0x53c,lVar7);
      puStack_60 = &LAB_1415f168c;
      FUN_141f88ac0(lVar4 + 0x534,*param_1);
    }
  }
  return;
}


