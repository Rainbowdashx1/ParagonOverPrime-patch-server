// Entry: 141f87780
// Requested addresses: 141f87780
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141f87780(longlong *param_1,longlong param_2,undefined8 param_3)

{
  undefined8 uVar1;
  byte bVar2;
  ushort uVar3;
  undefined4 uVar4;
  code *pcVar5;
  longlong lVar6;
  undefined8 *puVar7;
  uint uVar8;
  longlong lVar9;
  ulonglong uVar10;
  undefined1 *puVar11;
  longlong lVar12;
  longlong lVar13;
  undefined1 auStack_98 [32];
  code *pcStack_78;
  char acStack_68 [4];
  uint uStack_64;
  undefined8 uStack_60;
  longlong lStack_58;
  undefined4 uStack_50;
  undefined2 uStack_4c;
  undefined1 uStack_4a;
  longlong *plStack_48;
  undefined8 uStack_40;
  ulonglong uStack_38;
  
  puVar7 = *(undefined8 **)(param_2 + 0x20);
  uVar1 = *puVar7;
  uVar4 = *(undefined4 *)(puVar7 + 1);
  *(longlong *)(param_2 + 0x20) = (longlong)puVar7 + 0xc;
  uStack_40 = 0x141f877c9;
  lVar9 = FUN_141f6db20(uVar1,CONCAT44(uVar4,(int)uVar1));
  puVar11 = auStack_98;
  uStack_38 = _DAT_146061e68 ^ (ulonglong)acStack_68;
  plStack_48 = param_1;
  uStack_40 = param_3;
  if ((*(uint *)(lVar9 + 0xb0) >> 10 & 1) == 0) {
    pcStack_78 = FUN_141f75880;
    FUN_141f63340(param_1,lVar9,param_2,param_3);
    puVar11 = auStack_98;
  }
  else {
    if ((*(uint *)(lVar9 + 0xb0) & 0x12051cc) != 0) {
      uVar8 = (**(code **)(*param_1 + 0x228))(param_1,lVar9,param_2);
      puVar11 = auStack_98;
      lVar13 = 0;
      if ((uVar8 & 1) != 0) {
        uVar3 = *(ushort *)(lVar9 + 0xb6);
        if (uVar3 == 0) {
          uVar10 = 0;
          puVar11 = auStack_98;
        }
        else {
          uVar10 = (ulonglong)uVar3 + 0x1e;
          if (uVar10 <= (ulonglong)uVar3 + 0xf) {
            uVar10 = 0xffffffffffffff0;
          }
          uVar10 = uVar10 & 0xfffffffffffffff0;
          FUN_1443f2050();
          puVar11 = auStack_98 + -uVar10;
          uVar10 = (longlong)&uStack_60 + -uVar10 + 7 & 0xfffffffffffffff0;
        }
        lVar13 = *(longlong *)(param_2 + 0x20);
        *(undefined8 *)(puVar11 + -8) = 0x141f672d0;
        func_0x0001443f7460(uVar10,0);
        lStack_58 = *(longlong *)(lVar9 + 0x50);
        uStack_50 = 0xffffffff;
        uStack_4c = 0x101;
        uStack_4a = 0;
        uStack_60 = lVar9;
        *(undefined8 *)(puVar11 + -8) = 0x141f672f6;
        FUN_140bdc250(&uStack_60);
        uStack_64 = uVar8;
        if (lStack_58 != 0) {
          do {
            lVar6 = lStack_58;
            if ((*(uint *)(lStack_58 + 0x40) & 0x480) != 0x80) break;
            lVar12 = (longlong)*(int *)(lStack_58 + 0x4c) + uVar10;
            if (((*(uint *)(*(longlong *)(lStack_58 + 8) + 0x10) >> 0x11 & 1) == 0) ||
               (*(int *)(lStack_58 + 0x38) != 1)) {
              bVar2 = **(byte **)(param_2 + 0x20);
              *(byte **)(param_2 + 0x20) = *(byte **)(param_2 + 0x20) + 1;
              uVar1 = *(undefined8 *)(param_2 + 0x18);
              pcVar5 = *(code **)((ulonglong)bVar2 * 8 + 0x146194490);
              *(undefined1 **)(puVar11 + -8) = &LAB_141f6739d;
              (*pcVar5)(uVar1,param_2,lVar12);
            }
            else {
              acStack_68[0] = '\0';
              bVar2 = **(byte **)(param_2 + 0x20);
              *(byte **)(param_2 + 0x20) = *(byte **)(param_2 + 0x20) + 1;
              uVar1 = *(undefined8 *)(param_2 + 0x18);
              pcVar5 = *(code **)((ulonglong)bVar2 * 8 + 0x146194490);
              *(undefined8 *)(puVar11 + -8) = 0x141f67364;
              (*pcVar5)(uVar1,param_2,acStack_68);
              if (acStack_68[0] != '\0') {
                *(byte *)((ulonglong)*(byte *)(lVar6 + 0x79) + lVar12) =
                     ~*(byte *)(lVar6 + 0x7b) &
                     *(byte *)((ulonglong)*(byte *)(lVar6 + 0x79) + lVar12) |
                     *(byte *)(lVar6 + 0x7a);
              }
            }
            lStack_58 = *(longlong *)(lVar6 + 0x20);
            *(undefined8 *)(puVar11 + -8) = 0x141f673ae;
            FUN_140bdc250(&uStack_60);
          } while (lStack_58 != 0);
          param_1 = plStack_48;
        }
        lVar6 = *param_1;
        uVar1 = *(undefined8 *)(param_2 + 0x78);
        *(longlong *)(puVar11 + 0x20) = param_2;
        pcVar5 = *(code **)(lVar6 + 0x230);
        *(undefined8 *)(puVar11 + -8) = 0x141f673db;
        (*pcVar5)(param_1,lVar9,uVar10,uVar1);
        param_3 = uStack_40;
        uVar8 = uStack_64;
      }
      if ((uVar8 & 2) == 0) {
        *(undefined8 *)(puVar11 + -8) = 0x141f67413;
        FUN_141f7b1c0(param_1,param_2,param_3,lVar9);
        goto LAB_141f6742f;
      }
      if (lVar13 != 0) {
        *(longlong *)(param_2 + 0x20) = lVar13;
      }
    }
    *(undefined8 *)(puVar11 + -8) = 0x141f67400;
    FUN_141e12d60(lVar9,param_1,param_2,param_3);
  }
LAB_141f6742f:
  uVar10 = uStack_38 ^ (ulonglong)acStack_68;
  *(undefined8 *)(puVar11 + -8) = 0x141f6743b;
  FUN_1443f1b00(uVar10);
  return;
}


