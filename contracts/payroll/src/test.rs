#![cfg(test)]

// Sửa lỗi import: Dùng 'super::'
use super::{PayrollContract, PayrollContractClient};
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn test_payroll_logic() {
    let env = Env::default();
    env.mock_all_auths(); // Cho phép bỏ qua kiểm tra "require_auth"

    // Tạo các địa chỉ ví giả
    let admin = Address::generate(&env);
    let employee1 = Address::generate(&env);
    let employee2 = Address::generate(&env);

    // Đăng ký hợp đồng
    let contract_id = env.register(PayrollContract, ());
    let client = PayrollContractClient::new(&env, &contract_id);

    // 1. Khởi tạo (Initialize) hợp đồng
    client.initialize(&admin);

    // 2. Kiểm tra Thêm/Cập nhật Lương
    client.set_salary(&employee1, &5000);
    client.set_salary(&employee2, &8000);

    // 3. Kiểm tra Lấy Lương
    assert_eq!(client.get_salary(&employee1), 5000);
    assert_eq!(client.get_salary(&employee2), 8000);

    // 4. Kiểm tra Xóa Nhân viên
    client.remove_employee(&employee1);

    // 5. Kiểm tra lại lương của nhân viên đã xóa
    assert_eq!(client.get_salary(&employee1), 0); // Phải bằng 0
    assert_eq!(client.get_salary(&employee2), 8000); // Vẫn phải là 8000
}