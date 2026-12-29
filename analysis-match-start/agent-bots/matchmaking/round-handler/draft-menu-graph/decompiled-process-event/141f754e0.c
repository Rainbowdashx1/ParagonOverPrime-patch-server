// Entry: 141f754e0
// Requested addresses: 141f754e0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141f754e0(longlong *param_1,longlong param_2,undefined4 *param_3)

{
  ushort uVar1;
  undefined2 uVar2;
  code *pcVar3;
  uint uVar4;
  longlong lVar5;
  uint uVar6;
  longlong *plVar7;
  longlong lVar8;
  undefined1 *puVar9;
  undefined1 *puVar10;
  undefined1 *puVar11;
  ulonglong uVar12;
  ulonglong uVar13;
  int iVar14;
  longlong *plVar15;
  longlong lVar16;
  undefined1 auStack_128 [32];
  undefined8 uStack_108;
  undefined4 auStack_f8 [3];
  undefined1 uStack_e9;
  undefined *puStack_e8;
  undefined2 uStack_e0;
  longlong lStack_d8;
  longlong *plStack_d0;
  undefined8 uStack_c8;
  ulonglong uStack_c0;
  undefined8 uStack_b8;
  undefined8 uStack_b0;
  longlong lStack_88;
  undefined4 uStack_80;
  undefined4 uStack_7c;
  undefined8 uStack_78;
  longlong lStack_70;
  longlong lStack_68;
  undefined8 uStack_60;
  undefined1 uStack_58;
  ulonglong uStack_48;
  
  puVar11 = auStack_128;
  uStack_48 = _DAT_146061e68 ^ (ulonglong)auStack_f8;
  iVar14 = *(int *)((longlong)param_1 + 0xc);
  lVar16 = 0;
  if (iVar14 < _DAT_1461958d4) {
    uVar6 = iVar14 >> 0x1f & 0xffff;
    uVar4 = iVar14 + uVar6;
    lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
            (longlong)(int)((uVar4 & 0xffff) - uVar6) * 0x18;
  }
  else {
    lVar8 = 0;
  }
  if ((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) {
    if ((*(uint *)(param_2 + 0xb0) & 0x400) == 0) {
      uVar4 = *(uint *)(param_2 + 0x68);
    }
    else {
      uVar4 = (**(code **)(*param_1 + 0x228))(param_1,param_2,0);
      if ((uVar4 & 1) != 0) {
        uStack_108 = 0;
        (**(code **)(*param_1 + 0x230))(param_1,param_2,param_3,0);
      }
      uVar4 = uVar4 & 2;
    }
    puVar11 = auStack_128;
    if (uVar4 != 0) {
      if (*(longlong *)(param_2 + 200) != 0) {
        auStack_f8[0] = *(undefined4 *)(param_2 + 0xd0);
        param_2 = *(longlong *)(param_2 + 200);
        param_3 = auStack_f8;
      }
      uVar12 = 0;
      if ((*(uint *)(param_2 + 0xb0) & 0x8000) != 0) {
        uVar12 = (**(code **)(**(longlong **)(param_2 + 0x20) + 0x338))
                           (*(longlong **)(param_2 + 0x20),param_1,param_2);
      }
      puVar9 = auStack_128;
      puVar11 = auStack_128;
      uVar13 = uVar12;
      if (uVar12 == 0) {
        iVar14 = *(int *)(param_2 + 0x58);
        if (iVar14 == 0) {
          uVar13 = 0;
        }
        else {
          lVar8 = FUN_1443f2050();
          puVar9 = auStack_128 + -lVar8;
          uVar13 = (longlong)auStack_f8 + -lVar8 + 0xf & 0xfffffffffffffff0;
        }
        uVar1 = *(ushort *)(param_2 + 0xb6);
        *(undefined1 **)(puVar9 + -8) = &LAB_141f75658;
        func_0x0001443f7460(uVar1 + uVar13,0,(longlong)(int)(iVar14 - (uint)uVar1));
        puVar11 = puVar9;
      }
      uVar2 = *(undefined2 *)(param_2 + 0xb6);
      *(undefined8 *)(puVar11 + -8) = 0x141f7566b;
      func_0x0001443f7454(uVar13,param_3,uVar2);
      lVar8 = *(longlong *)(param_2 + 0x50);
      puStack_e8 = &UNK_144f3e2c8;
      uStack_c8 = *(undefined8 *)(param_2 + 0x60);
      uStack_e0 = 0x100;
      uStack_b8 = 0;
      uStack_b0 = 0;
      lStack_88 = 0;
      uStack_80 = 0;
      uStack_7c = 8;
      uStack_78 = 0;
      lStack_70 = 0;
      lStack_68 = lVar8;
      uStack_60 = 0;
      uStack_58 = 0;
      if ((*(uint *)(param_2 + 0xb0) & 0x400000) != 0) {
        plVar15 = &lStack_70;
        puVar10 = puVar11;
        if (lVar8 != 0) {
          do {
            puVar11 = puVar10;
            if (-1 < (char)*(ulonglong *)(lVar8 + 0x40)) break;
            if ((*(ulonglong *)(lVar8 + 0x40) >> 8 & 1) != 0) {
              puVar11 = puVar10 + -0x30;
              plVar7 = (longlong *)((ulonglong)(puVar10 + 0xf) & 0xfffffffffffffff0);
              plVar7[1] = (longlong)*(int *)(lVar8 + 0x4c) + (longlong)param_3;
              *plVar7 = lVar8;
              if (*plVar15 == 0) {
                *plVar15 = (longlong)plVar7;
              }
              else {
                *(longlong **)(*plVar15 + 0x10) = plVar7;
                plVar15 = (longlong *)(*plVar15 + 0x10);
                puVar11 = puVar10 + -0x30;
              }
            }
            lVar8 = *(longlong *)(lVar8 + 0x20);
            puVar10 = puVar11;
          } while (lVar8 != 0);
          if (*plVar15 != 0) {
            *(undefined8 *)(*plVar15 + 0x10) = 0;
          }
        }
      }
      lStack_d8 = param_2;
      plStack_d0 = param_1;
      uStack_c0 = uVar13;
      if ((uVar12 == 0) && (plVar15 = *(longlong **)(param_2 + 0xc0), plVar15 != (longlong *)0x0)) {
        do {
          if ((*(uint *)(plVar15 + 8) >> 9 & 1) == 0) {
            lVar8 = (longlong)*(int *)((longlong)plVar15 + 0x4c) + uStack_c0;
            pcVar3 = *(code **)(*plVar15 + 0xf8);
            *(undefined1 **)(puVar11 + -8) = &LAB_141f7578c;
            (*pcVar3)(plVar15,lVar8);
          }
          else {
            iVar14 = *(int *)((longlong)plVar15 + 0x3c);
            lVar8 = plVar15[7];
            lVar5 = (longlong)*(int *)((longlong)plVar15 + 0x4c) + uStack_c0;
            *(undefined8 *)(puVar11 + -8) = 0x141f75777;
            func_0x0001443f7460(lVar5,0,(longlong)(iVar14 * (int)lVar8));
          }
          plVar15 = (longlong *)plVar15[4];
        } while (plVar15 != (longlong *)0x0);
      }
      if (*(ushort *)(param_2 + 0xb8) != 0xffff) {
        lVar16 = (longlong)param_3 + (ulonglong)*(ushort *)(param_2 + 0xb8);
      }
      *(undefined8 *)(puVar11 + -8) = 0x141f757c2;
      FUN_141e12d60(param_2,param_1,&puStack_e8,lVar16);
      if (uVar12 == 0) {
        for (plVar15 = *(longlong **)(param_2 + 0x80); plVar15 != (longlong *)0x0;
            plVar15 = (longlong *)plVar15[0xd]) {
          iVar14 = *(int *)((longlong)plVar15 + 0x3c) * (int)plVar15[7];
          lVar16 = (longlong)*(int *)((longlong)plVar15 + 0x4c);
          if ((int)(uint)*(ushort *)(param_2 + 0xb6) < *(int *)((longlong)plVar15 + 0x4c) + iVar14)
          {
            if ((~(byte)((ulonglong)plVar15[8] >> 0x24) & 1) != 0) {
              lVar16 = lVar16 + uStack_c0;
              pcVar3 = *(code **)(*plVar15 + 0xf0);
              *(undefined8 *)(puVar11 + -8) = 0x141f75811;
              (*pcVar3)(plVar15,lVar16);
            }
          }
          else if ((~(byte)((ulonglong)plVar15[8] >> 8) & 1) != 0) {
            lVar8 = uStack_c0 + lVar16;
            *(undefined1 **)(puVar11 + -8) = &LAB_141f75831;
            func_0x0001443f7454((longlong)param_3 + lVar16,lVar8,(longlong)iVar14);
          }
        }
      }
      puStack_e8 = &UNK_144f3e2c8;
      if (lStack_88 != 0) {
        *(undefined1 **)(puVar11 + -8) = &LAB_141f75853;
        FUN_141ca4720();
      }
    }
  }
  uVar12 = uStack_48 ^ (ulonglong)auStack_f8;
  *(undefined8 *)(puVar11 + -8) = 0x141f75862;
  FUN_1443f1b00(uVar12);
  return;
}


