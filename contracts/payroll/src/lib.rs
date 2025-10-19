#![no_std]
use soroban_sdk::{
    contract, contractimpl, symbol_short, token, Address, Env, Map, Symbol,
};

// --- Khai báo các "Khóa" để lưu trữ dữ liệu ---
const ADMIN: Symbol = symbol_short!("ADMIN");    // Lưu địa chỉ ví của chủ cửa hàng
const SALARIES: Symbol = symbol_short!("SALARY"); // Lưu Map (danh sách) lương

#[contract]
pub struct PayrollContract;

#[contractimpl]
impl PayrollContract {
    /// HÀM KHỞI TẠO: Phải được gọi 1 lần duy nhất sau khi deploy
    /// Thiết lập ai là chủ (admin) của hợp đồng này.
    pub fn initialize(env: Env, admin: Address) {
        // Kiểm tra xem admin đã được cài đặt chưa
        if env.storage().instance().has(&ADMIN) {
            panic!("Hợp đồng đã được khởi tạo");
        }
        // Lưu địa chỉ 'admin' vào bộ nhớ
        env.storage().instance().set(&ADMIN, &admin);
    }

    /// HÀM CỦA ADMIN: Thêm hoặc cập nhật lương cho một nhân viên.
    pub fn set_salary(env: Env, employee: Address, amount: i128) {
        // Yêu cầu: Người gọi hàm này phải là Admin
        Self::check_admin(&env);

        // Lấy danh sách lương hiện tại từ bộ nhớ
        let mut salaries: Map<Address, i128> = env
            .storage()
            .instance()
            .get(&SALARIES)
            .unwrap_or_else(|| Map::new(&env)); // Nếu chưa có, tạo Map mới

        // Cập nhật lương cho nhân viên
        salaries.set(employee, amount);

        // Lưu danh sách lương mới trở lại bộ nhớ
        env.storage().instance().set(&SALARIES, &salaries);
    }

    /// HÀM CỦA ADMIN: Xóa một nhân viên khỏi danh sách lương.
    pub fn remove_employee(env: Env, employee: Address) {
        // Yêu cầu: Người gọi hàm này phải là Admin
        Self::check_admin(&env);

        let mut salaries: Map<Address, i128> =
            env.storage().instance().get(&SALARIES).unwrap();

        // Xóa nhân viên
        salaries.remove(employee);

        // Lưu lại danh sách
        env.storage().instance().set(&SALARIES, &salaries);
    }

    /// HÀM CỦA ADMIN: Trả lương cho TẤT CẢ nhân viên trong danh sách
    /// 'token' là địa chỉ Hợp đồng của loại tiền bạn muốn trả (ví dụ: USDC, XLM)
    pub fn pay_payroll(env: Env, token: Address) {
        // Yêu cầu: Người gọi hàm này phải là Admin
        Self::check_admin(&env);
        
        // Lấy địa chỉ ví của chính hợp đồng này (nơi đang giữ tiền)
        let contract_address = env.current_contract_address();

        // Tạo một "client" để tương tác với hợp đồng Token
        let token_client = token::Client::new(&env, &token);

        let salaries: Map<Address, i128> =
            env.storage().instance().get(&SALARIES).unwrap();

        // Vòng lặp: Lặp qua từng (nhân viên, lương) trong danh sách
        for (employee, salary) in salaries.iter() {
            // Chuyển tiền!
            // Gửi 'salary' (lương) từ 'contract_address' (ví hợp đồng) đến 'employee' (ví nhân viên)
            token_client.transfer(&contract_address, &employee, &salary);
        }
    }

    // --- HÀM CHỈ ĐỌC (Getter Functions) ---

    /// HÀM CÔNG KHAI: Xem lương của một nhân viên
    pub fn get_salary(env: Env, employee: Address) -> i128 {
        let salaries: Map<Address, i128> = env
            .storage()
            .instance()
            .get(&SALARIES)
            .unwrap_or_else(|| Map::new(&env));

        // Trả về lương của nhân viên, nếu không tìm thấy, trả về 0
        salaries.get(employee).unwrap_or(0)
    }

    /// HÀM CÔNG KHAI: Lấy toàn bộ danh sách lương (cho frontend)
    pub fn get_all_salaries(env: Env) -> Map<Address, i128> {
        env.storage()
            .instance()
            .get(&SALARIES)
            .unwrap_or_else(|| Map::new(&env))
    }

    // --- Hàm nội bộ (Helper Function) ---
    
    /// HÀM KIỂM TRA: Kiểm tra xem người gọi có phải là Admin không
    fn check_admin(env: &Env) {
        let admin: Address = env.storage().instance().get(&ADMIN).unwrap();
        admin.require_auth(); // Dừng thực thi nếu người gọi không phải admin
    }
}

mod test;